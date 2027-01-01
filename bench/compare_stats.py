"""Checks `correlate`, `regress` and `compare` against SciPy and statsmodels.

    cargo build --release && python bench/compare_stats.py [ROUNDS]
"""
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
import pandas as pd
import statsmodels.api as sm
from scipy import stats

QUARTILE = Path(__file__).parent.parent / "target/release/quartile"
SCRIPT = """
let t = load "t.csv"
t |> correlate y, a, b, n, yes |> save "cor.csv"
t |> regress y on a, b, n, yes |> save "reg.csv"
t |> compare y by g |> save "cmp.csv"
t |> compare yes by g |> save "rate.csv"
"""


def same(got, want, what):
    np.testing.assert_allclose(got, want, rtol=1e-7, atol=1e-11, err_msg=what)


def round_(seed):
    rng = np.random.default_rng(seed)
    n = int(rng.choice([12, 40, 1000, 100_000]))
    offset = rng.choice([0, 1000])
    a = rng.normal(offset, 3, n)
    t = pd.DataFrame({
        "a": a,
        "b": a * rng.uniform(-1, 1) + rng.exponential(2, n),
        "n": rng.integers(-3, 9, n),
        "yes": rng.random(n) < 0.4,
        "g": rng.choice(["A", "B", "C"], n, p=[0.5, 0.3, 0.2]),
    })
    t.loc[:5, "g"] = list("AABBCC")
    t.loc[:5, "yes"] = [True, False] * 3
    effect = rng.choice([0, 0.05, 2])
    t["y"] = 5 + effect * (t.a - offset) - t.n * effect + (t.g == "B") * effect + rng.normal(0, 2, n)
    with tempfile.TemporaryDirectory() as d:
        d = Path(d)
        t.to_csv(d / "t.csv", index=False)
        (d / "s.qtl").write_text(SCRIPT)
        subprocess.run([QUARTILE, "run", d / "s.qtl"], check=True)
        cor, reg, cmp, rate = (pd.read_csv(d / f"{f}.csv") for f in ["cor", "reg", "cmp", "rate"])

    names = ["y", "a", "b", "n", "yes"]
    numbers = t[names].astype(float)
    same(cor[names], np.corrcoef(numbers.T), "correlate")

    fit = sm.OLS(numbers.y, sm.add_constant(numbers[["a", "b", "n", "yes"]])).fit()
    low, high = fit.conf_int().to_numpy().T
    for column, want in [("estimate", fit.params), ("std_error", fit.bse), ("low", low), ("high", high),
                         ("p_value", fit.pvalues), ("r_squared", [fit.rsquared] * 5)]:
        same(reg[column], want, f"regress {column}")

    for got, column in [(cmp, "y"), (rate, "yes")]:
        first = numbers[column][t.g == "A"]
        for i, g in enumerate("ABC"):
            values = numbers[column][t.g == g]
            row = got.iloc[i]
            assert row.g == g and row.rows == len(values)
            same(row["mean"], values.mean(), "mean")
            if i:
                test = stats.ttest_ind(values, first, equal_var=False)
                same(row.p_value, test.pvalue, f"compare p, {column}")
                same([row.low, row.high], test.confidence_interval(0.95), f"compare range, {column}")


rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 20
for seed in range(rounds):
    round_(seed)
print(f"{rounds} rounds agree with SciPy and statsmodels")

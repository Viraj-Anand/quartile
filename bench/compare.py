"""Checks Quartile against pandas on random tables with missing values.

    cargo build --release && python bench/compare.py [ROUNDS]
"""
import os
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
import pandas as pd

QUARTILE = Path(__file__).parent.parent / "target/release/quartile"
SCRIPT = """
let t = load "t.csv"
let r = load "r.csv"
t |> derive y = if (a ?? 7) % 3 == 0 { (x ?? 0.5) * k } else { k - 1.5 }
  |> where y > -20 or s == "s1"
  |> derive q = k // 4, m = k % 4
  |> save "o1.csv"
t |> drop missing x |> group k, s { n = count(), total = sum(x), low = min(x), high = max(x), mid = median(x), sd = std(x), kinds = distinct(b) } |> save "o2.csv"
t |> select k, s, a |> left_join r on k, s |> save "o3.csv"
t |> select k, s, a |> join r on k, s |> save "o4.csv"
t |> sort s, -a, x |> save "o5.csv"
t |> group a { n = count(), biggest = max(b) } |> save "o6.csv"
let u = load "u.csv"
let u1 = u |> select code, v
let u2 = u |> select wide, far, v
t |> join u1 on code |> save "o7.csv"
t |> left_join u2 on wide, far |> save "o8.csv"
t |> group wide, far { n = count(), kinds = distinct(code) } |> save "o9.csv"
t |> sort -code, x |> take 7 |> save "o10.csv"
t |> group code { total = sum(b) } |> save "o11.csv"
"""


def same(got, want, what):
    want = want.reset_index(drop=True)
    pd.testing.assert_frame_equal(got, want, check_dtype=False, rtol=1e-9, atol=1e-9, obj=what)


def round_(seed):
    rng = np.random.default_rng(seed)
    n = int(rng.choice([1, 2, 50, 1000, 200_000]))
    k_max = int(rng.choice([2, 30, 5000, 10**9]))
    t = pd.DataFrame({
        "k": rng.integers(-k_max, k_max, n),
        "s": rng.choice([f"s{i}" for i in range(12)], n),
        "a": pd.array(rng.integers(-5, 40, n), dtype="Int64"),
        "x": rng.normal(0, 10, n).round(3) + 0.0005,
        "b": rng.integers(0, 6, n),
    })
    # Many different texts, and keys that are too wide to fit in one number.
    t["code"] = "c" + pd.Series(rng.integers(0, n, n)).astype(str)
    wide = rng.integers(-2**62, 2**62, (n // 2 + 1, 2))[rng.integers(0, n // 2 + 1, n)]
    t["wide"], t["far"] = wide[:, 0], wide[:, 1]
    u = t[["code", "wide", "far"]].sample(frac=0.7, random_state=seed)
    u = pd.concat([u, u.head(3)]).assign(v=lambda d: np.arange(len(d)))
    t.loc[rng.random(n) < 0.1, "a"] = pd.NA
    t.loc[rng.random(n) < 0.1, "x"] = np.nan
    # Whole columns of missing values have no type; keep one real value.
    t.loc[0, ["a", "x"]] = [3, 1.25]
    r = t[["k", "s"]].sample(min(n, 500), random_state=seed).assign(w=lambda d: np.arange(len(d)))
    r = pd.concat([r, r.head(3)])

    with tempfile.TemporaryDirectory() as d:
        d = Path(d)
        t.to_csv(d / "t.csv", index=False)
        r.to_csv(d / "r.csv", index=False)
        u.to_csv(d / "u.csv", index=False)
        (d / "s.qtl").write_text(SCRIPT)
        env = dict(os.environ, QUARTILE_THREADS=str(rng.choice([1, 3, 4])))
        if rng.random() < 0.4:
            # Read the files in batches, as if they were too large for memory.
            env["QUARTILE_BATCH"] = str(rng.choice([100, 5000]) if n <= 1000 else 1_000_000)
        if n <= 1000 and rng.random() < 0.5:
            env["QUARTILE_INTERPRET"] = "1"
        subprocess.run([QUARTILE, "run", d / "s.qtl"], check=True, env=env)
        o = [pd.read_csv(d / f"o{i}.csv") for i in range(1, 12)]

    a = t.a.astype("float64")
    y = np.where(a.fillna(7) % 3 == 0, t.x.fillna(0.5) * t.k, t.k - 1.5)
    w = t.assign(a=a, y=y)
    w = w[(w.y > -20) | (w.s == "s1")]
    same(o[0], w.assign(q=w.k // 4, m=w.k % 4), "derive and where")

    g = t.dropna(subset=["x"]).groupby(["k", "s"], sort=False).agg(
        n=("x", "size"), total=("x", "sum"), low=("x", "min"), high=("x", "max"),
        mid=("x", "median"), sd=("x", "std"), kinds=("b", "nunique")).reset_index()
    same(o[1], g, "group")
    left = t[["k", "s"]].assign(a=a)
    same(o[2], left.merge(r, on=["k", "s"], how="left"), "left join")
    same(o[3], left.merge(r, on=["k", "s"]), "join")
    same(o[4], t.assign(a=a).sort_values(["s", "a", "x"], ascending=[True, False, True], kind="stable"), "sort")
    same(o[5], t.assign(a=a).groupby("a", sort=False, dropna=False).agg(n=("b", "size"), biggest=("b", "max")).reset_index(), "group with missing key")
    t = t.assign(a=a)
    same(o[6], t.merge(u.drop(columns=["wide", "far"]), on="code"), "join on text")
    same(o[7], t.merge(u.drop(columns=["code"]), on=["wide", "far"], how="left"), "left join on wide keys")
    same(o[8], t.groupby(["wide", "far"], sort=False).agg(n=("b", "size"), kinds=("code", "nunique")).reset_index(), "group by wide keys")
    same(o[9], t.sort_values(["code", "x"], ascending=[False, True], kind="stable").head(7), "sort and take")
    same(o[10], t.groupby("code", sort=False).agg(total=("b", "sum")).reset_index(), "group by text")


rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 20
for seed in range(rounds):
    round_(seed)
print(f"{rounds} rounds agree with pandas")

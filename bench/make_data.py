"""Writes bench/data/sales.csv: python bench/make_data.py [ROWS]"""
import sys
from pathlib import Path

import numpy as np
import pandas as pd

rows = int(sys.argv[1]) if len(sys.argv) > 1 else 5_000_000
rng = np.random.default_rng(1)
out = Path(__file__).parent / "data"
out.mkdir(exist_ok=True)
pd.DataFrame({
    "customer": rng.integers(0, 100_000, rows),
    "country": rng.choice([f"country{i}" for i in range(50)], rows),
    "price": rng.uniform(1, 500, rows).round(2),
    "quantity": rng.integers(1, 20, rows),
    "discount": rng.choice([0.0, 0.05, 0.1, 0.25], rows),
}).to_csv(out / "sales.csv", index=False)

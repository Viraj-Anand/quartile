import sys, time
from pathlib import Path
import numpy as np
import pandas as pd

data = Path(__file__).parent / "data"
t = time.perf_counter()
sales = pd.read_csv(data / "sales.csv")
print(f"load     {(time.perf_counter() - t) * 1000:8.0f} ms")

t = time.perf_counter()
s = sales[(sales.quantity > 2) & (sales.price < 450)]
gross = s.price * s.quantity
paid = np.where(gross > 1000, gross * (1 - s.discount) * 0.98, gross * (1 - s.discount))
s = s.assign(paid=paid)
s = s[s.paid > 50]
r = s.groupby("country", sort=False).agg(n=("paid", "size"), revenue=("paid", "sum"), average=("paid", "mean"), top=("paid", "max"))
r = r.sort_values("revenue", ascending=False).reset_index()
print(f"country  {(time.perf_counter() - t) * 1000:8.0f} ms")
r.to_csv(data / "pandas_country.csv", index=False)

t = time.perf_counter()
c = sales.groupby("customer", sort=False).agg(spent=("price", "sum"), orders=("price", "size")).reset_index()
c = c.sort_values(["spent", "customer"], ascending=[False, True]).head(100)
print(f"customer {(time.perf_counter() - t) * 1000:8.0f} ms")
c.to_csv(data / "pandas_customer.csv", index=False)

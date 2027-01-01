import time
from pathlib import Path
import polars as pl

data = Path(__file__).parent / "data"
t = time.perf_counter()
sales = pl.read_csv(data / "sales.csv")
print(f"load     {(time.perf_counter() - t) * 1000:8.0f} ms")

t = time.perf_counter()
gross = pl.col("price") * pl.col("quantity")
net = gross * (1 - pl.col("discount"))
r = (
    sales.lazy()
    .filter((pl.col("quantity") > 2) & (pl.col("price") < 450))
    .with_columns(paid=pl.when(gross > 1000).then(net * 0.98).otherwise(net))
    .filter(pl.col("paid") > 50)
    .group_by("country")
    .agg(n=pl.len(), revenue=pl.sum("paid"), average=pl.mean("paid"), top=pl.max("paid"))
    .sort("revenue", descending=True)
    .collect()
)
print(f"country  {(time.perf_counter() - t) * 1000:8.0f} ms")
r.write_csv(data / "polars_country.csv")

t = time.perf_counter()
c = (
    sales.lazy()
    .group_by("customer")
    .agg(spent=pl.sum("price"), orders=pl.len())
    .sort(["spent", "customer"], descending=[True, False])
    .head(100)
    .collect()
)
print(f"customer {(time.perf_counter() - t) * 1000:8.0f} ms")
c.write_csv(data / "polars_customer.csv")

"""Checks reading and writing Excel and JSON files against openpyxl and Python's json.

    cargo build --release && python bench/compare_files.py [ROUNDS]
"""
import json
import os
import subprocess
import sys
import tempfile
from datetime import date, datetime, timedelta
from pathlib import Path

import numpy as np
import openpyxl

QUARTILE = Path(__file__).parent.parent / "target/release/quartile"
WORDS = ["plain", "", " spaced ", "NA", "ünïcode 😀", 'quote " and \\', "line\nbreak", "<tag> & more", "2026-01-02x", "007"]


def column(rng, kind, n):
    values = {
        "int": lambda: [int(v) for v in rng.integers(-10**12, 10**12, n)],
        "float": lambda: [float(v) + 0.5 for v in rng.integers(-1000, 1000, n)],
        "tiny": lambda: [float(v) for v in rng.normal(0, 1e-7, n)],
        "bool": lambda: [bool(v) for v in rng.random(n) < 0.5],
        "text": lambda: [WORDS[i] for i in rng.integers(0, len(WORDS), n)],
        "date": lambda: [date(2000, 1, 1) + timedelta(int(v)) for v in rng.integers(-20000, 20000, n)],
    }[kind]()
    return [None if gone else v for v, gone in zip(values, rng.random(n) < rng.choice([0, 0.2]))]


def quartile(folder, script):
    (folder / "s.qtl").write_text(script)
    env = dict(os.environ, QUARTILE_THREADS=str(np.random.randint(1, 5)))
    subprocess.run([QUARTILE, "run", folder / "s.qtl"], check=True, env=env)


def same(got, want, what):
    assert len(got) == len(want), (what, len(got), len(want))
    for i, (g, w) in enumerate(zip(got, want)):
        for name in w:
            a, b = g.get(name), w[name]
            close = isinstance(a, (int, float)) and isinstance(b, float) and abs(a - b) <= 1e-12 * abs(b)
            assert a == b or close, (what, i, name, a, b)


def round_(seed):
    rng = np.random.default_rng(seed)
    n = int(rng.choice([1, 5, 300, 70_000 if seed % 8 == 0 else 1000]))
    kinds = [str(k) for k in rng.choice(["int", "float", "tiny", "bool", "text", "date"], rng.integers(1, 7))]
    columns = {f"c{i} {k}": column(rng, k, n) for i, k in enumerate(kinds)}
    columns["last"] = list(range(n))
    rows = [dict(zip(columns, row)) for row in zip(*columns.values())]

    def iso(v):
        return v.isoformat() if isinstance(v, date) else v
    plain = [{k: iso(v) for k, v in r.items()} for r in rows]
    # Quartile reads a few words, such as NA, as missing in Excel files, as in CSV files.
    def cell(v):
        return None if v in ("", "NA") else v
    with tempfile.TemporaryDirectory() as folder:
        folder = Path(folder)
        form = seed % 3
        if form == 0:
            text = json.dumps(plain, indent=rng.choice([None, 2]) and 2, ensure_ascii=bool(rng.random() < 0.5))
        elif form == 1:
            text = json.dumps({"status": "ok", "tags": ["a"], "items": plain, "next": {"page": 2}})
        else:
            # Missing members instead of null.
            text = "\n".join(json.dumps({k: v for k, v in r.items() if v is not None}) for r in plain)
        (folder / "a.json").write_text(text, encoding="utf-8")
        quartile(folder, 'let t = load "a.json"\nt |> save "b.json"\nt |> save "b.jsonl"\nt |> save "b.xlsx"\nt |> save "b.parquet"')
        same(json.loads((folder / "b.json").read_text(encoding="utf-8")), plain, "json")
        lines = (folder / "b.jsonl").read_text(encoding="utf-8").splitlines()
        same([json.loads(line) for line in lines], plain, "json lines")
        # In batches, as if the table were too large for memory.
        (folder / "s.qtl").write_text('let t = load "b.parquet"\nt |> where last >= 0 |> save "l.json"\nt |> where last >= 0 |> save "l.xlsx"')
        subprocess.run([QUARTILE, "run", folder / "s.qtl"], check=True, env=dict(os.environ, QUARTILE_BATCH="1000"))
        same(json.loads((folder / "l.json").read_text(encoding="utf-8")), plain, "json in batches")

        def sheet(name):
            got = list(openpyxl.load_workbook(folder / name).active.values)
            day = lambda v: v.date().isoformat() if isinstance(v, datetime) else v
            return [dict(zip(got[0], map(day, r))) for r in got[1:]]
        written = [{k: None if v == "" else v for k, v in r.items()} for r in plain]
        same([{k: None if v == "" else v for k, v in r.items()} for r in sheet("b.xlsx")], written, "excel")
        same([{k: None if v == "" else v for k, v in r.items()} for r in sheet("l.xlsx")], written, "excel in batches")

        book = openpyxl.Workbook()
        book.active.title = "Notes"
        book.active.append(["nothing here"])
        book.active.append([1])
        data = book.create_sheet("Data")
        data.append(list(columns))
        for r in rows:
            data.append(list(r.values()))
        book.save(folder / "c.xlsx")
        quartile(folder, 'load "c.xlsx" sheet "Data" |> save "d.json"')
        same(json.loads((folder / "d.json").read_text(encoding="utf-8")),
             [{k: iso(cell(v)) for k, v in r.items()} for r in rows], "excel sheet")


rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 20
for seed in range(rounds):
    round_(seed)
print(f"{rounds} rounds agree with openpyxl and json")

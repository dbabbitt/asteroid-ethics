#!/usr/bin/env python3
"""Which premises of the small model does each decision in docs/decisions.md not cite? (#459)

A verdict that is called a decision may only not have been asked of a premise (#454, #455). This lists, for each
result with a row there, the sentences of docs/core.md that its ledger row doesn't name. It finds nothing by itself:
each has to be asked by a reader, and one that is named may not have been asked of every step (#379). Usage: python3 scripts/unasked.py [RESULT ...]"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SENTENCES = [("1 being heard", "R33 R18"), ("2 only what tells against it", "R37"), ("3 let me finish", "R17 R19"), ("4 arguing finds", "R23"),
             ("5 no right from a wrong", "R21"), ("6 letting go", "R5"), ("7 what others can tell", "R25"), ("8 acts, not circumstances", "R31"),
             ("9 no blame for what can't be done", "R20"), ("10 the least that is enough", "R28"), ("11 whoever made the doubt", "R15")]

ledger = {}
for line in (ROOT / "docs/premises.md").read_text().splitlines():
    if m := re.match(r"\| (\d+) \|", line):
        ledger[int(m[1])] = line.split(" | ")
rows = (ROOT / "docs/decisions.md").read_text().split("## The rows by the rule")[0]
asked = [int(a) for a in sys.argv[1:]] or sorted({int(n) for n in re.findall(r"^\| #(\d+)", rows, re.M)})
for n in asked:
    named = set(re.findall(r"R\d+", ledger[n][2]))
    print(f"#{n}: " + ("; ".join(s for s, ids in SENTENCES if not named & set(ids.split())) or "all asked"))

#!/usr/bin/env python3
"""Thin glue: derive ledger.json and LEDGER.md from ledger.tsv (standard library only, tiny input)."""
import csv, json, sys, collections, os
root = sys.argv[1] if len(sys.argv) > 1 else "."
with open(os.path.join(root, "ledger.tsv"), newline="") as f:
    rows = list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))
with open(os.path.join(root, "ledger.json"), "w") as f:
    json.dump({"schema": "ledger.tsv columns", "rows": rows}, f, indent=2, ensure_ascii=False)
    f.write("\n")
by = collections.OrderedDict()
for r in rows:
    by.setdefault(r["topic"], []).append(r)
out = ["# Ledger (sorted by topic)", "",
       "Generated from `ledger.tsv` by `scripts/build_views.py`. Do not edit by hand; edit `ledger.tsv` and rerun.", ""]
for t, rs in by.items():
    out.append("## " + t.capitalize())
    out.append("")
    for r in rs:
        src = []
        if r["doi"] != "-": src.append("doi:" + r["doi"])
        if r["url"] != "-": src.append(r["url"])
        out.append("### %s: %s" % (r["id"], r["claim"]))
        out.append("")
        out.append("- Status: **%s** (source date %s)" % (r["status"], r["date"]))
        out.append("- Statement: " + r["statement"])
        out.append("- Who: " + r["who"])
        out.append("- Source: " + "; ".join(src))
        if r["lean_ref"] != "-": out.append("- Lean: " + r["lean_ref"])
        if r["axioms"] != "-": out.append("- Axioms: " + r["axioms"])
        out.append("- What we checked: " + r["our_check"])
        out.append("- Source verification: " + r["verification"])
        if r["notes"] != "-": out.append("- Notes: " + r["notes"])
        out.append("")
with open(os.path.join(root, "LEDGER.md"), "w") as f:
    f.write("\n".join(out))
print("rows", len(rows))

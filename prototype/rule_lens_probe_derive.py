#!/usr/bin/env python3
"""Derive the rule-lens probe's declared models (ticket catherine-8qm).

Reads a frozen `.ct.json` model and writes a NEW file: the input bytes
verbatim plus an additive `rule_presentation` section whose rules are a
**transcription** of the frozen instance tables — one rule per `capture`
row, predicate `capture_selector = <frozen cell>`, action `<frozen
capture_artifact cell>`, policy `DeclaredDisjoint` (or `--policy
PriorityOrder` for the policy-gate variant). No cell is computed; the
cardinality evaluation stays in the model check.
"""
import argparse
import json
import sys


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--from", dest="src", required=True)
    ap.add_argument("--out", dest="out", required=True)
    ap.add_argument("--policy", default="DeclaredDisjoint",
                    choices=["DeclaredDisjoint", "PriorityOrder", "FirstMatch"])
    args = ap.parse_args()

    with open(args.src) as f:
        doc = json.load(f)
    if "rule_presentation" in doc:
        sys.exit(f"{args.src} already carries a rule_presentation")
    tables = doc["instance"]["tables"]
    selectors = tables.get("capture_selector") or {}
    artifacts = tables.get("capture_artifact") or {}
    if set(selectors) != set(artifacts):
        sys.exit("capture_selector and capture_artifact name sets differ")

    rules = [
        {
            "name": name,
            "predicate": {
                "kind": "cmp",
                "column": "capture_selector",
                "op": "eq",
                "value": selectors[name],
            },
            "action": artifacts[name],
        }
        for name in selectors
    ]
    doc["rule_presentation"] = {
        "domain": "capture",
        "columns": [{"name": "capture_selector", "type": "string"}],
        "rules": rules,
        "policy": args.policy,
    }
    with open(args.out, "w") as f:
        json.dump(doc, f, indent=1)
        f.write("\n")
    print(f"{args.out}: {len(rules)} transcription rule(s), policy {args.policy}")


if __name__ == "__main__":
    main()

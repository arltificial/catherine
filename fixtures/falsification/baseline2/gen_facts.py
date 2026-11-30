#!/usr/bin/env python3
"""Arm (ii) fact generator: corpus documents -> Soufflé .facts (TSV) for
falsify.dl. Deterministic transcription of the merged spec+impl instance;
no computed rows (the instance-custody rule).

Usage: gen_facts.py SPEC IMPL OUTDIR
"""
import json
import sys
from pathlib import Path


def load(p):
    with open(p) as f:
        return json.load(f)


def merge(docs):
    rows, tables = {}, {}
    for d in docs:
        for o, rs in d["instance"]["rows"].items():
            rows[o] = sorted(set(rows.get(o, [])) | set(rs))
        for a, t in d["instance"]["tables"].items():
            tables[a] = dict(tables.get(a, {}), **t)
    return rows, tables


def main():
    spec, impl, outdir = load(sys.argv[1]), load(sys.argv[2]), Path(sys.argv[3])
    outdir.mkdir(parents=True, exist_ok=True)
    rows, tables = merge([spec, impl])

    def facts(name, pairs):
        (outdir / f"{name}.facts").write_text(
            "".join(f"{a}\t{b}\n" for a, b in pairs))

    facts("chg", [(c, c) for c in rows["Change"]])
    facts("trans", [(t, t) for t in rows["Transition"]])
    facts("dt", [(d, d) for d in rows["DeployTarget"]])
    for rel in ["spec_core", "impl_core", "realize", "abstract", "pre", "post",
                "next", "canary_inj", "staged_inj", "prod_inj",
                "spec_owner", "impl_owner"]:
        facts(rel, tables[rel].items())
    print(f"facts written to {outdir}")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Arm (i) executable half — a small trace checker over the falsification
corpus. It reads the declared claims from the documents (xview equation
paths, the transition equation, the coproduct) and evaluates them over the
merged spec+impl instance with plain assertions. Same semantics as the
host's check surface: a path applies its arrows in listed order, an empty
rhs is the identity at the lead arrow's source.

Usage: trace_checker.py SPEC IMPL XVIEW1 XVIEW2   (exit 1 iff findings)
"""
import json
import sys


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


def ap(tables, path, x):
    for a in path:
        x = tables[a][x]
    return x


def arrow_src(docs, name):
    return next(a["src"] for d in docs
                for a in d["schema"]["arrows"] if a["name"] == name)


def equation_findings_doc(env, tag, d0):
    docs, rows, tables = env
    out = []
    for i, eq in enumerate(d0["schema"]["equations"]):
        lead = eq["lhs"][0]
        src = arrow_src(docs, lead)
        for c in rows[src]:
            lhs = ap(tables, eq["lhs"], c)
            rhs = ap(tables, eq["rhs"], c) if eq["rhs"] else c
            if lhs != rhs:
                out.append(
                    f"violation {tag}:eq-{i} "
                    f"[{'>'.join(eq['lhs'])}={'>' .join(eq['rhs']) or 'id'}]"
                    f": row {src}#{c}: lhs={lhs} rhs={rhs}")
    return out


def equation_findings(docs, tags, rows, tables):
    env = (docs, rows, tables)
    out = []
    for d0, tag in zip(docs, tags):
        out += equation_findings_doc(env, tag, d0)
    return out


def coproduct_findings_doc(d, rows, tables):
    out = []
    for a in d["schema"].get("coproducts", []):
        obj, inj = a["object"], a["arrows"]
        img = {}
        for ar in inj:
            for s, t in tables[ar].items():
                img.setdefault(t, []).append(ar)
        for r in rows[obj]:
            if r not in img:
                out.append(f"violation coverage: {obj}#{r}: uncovered")
            elif len(img[r]) > 1:
                out.append(
                    f"violation disjointness: {obj}#{r}: "
                    f"dual({','.join(img[r])})")
    return out


def coproduct_findings(docs, rows, tables):
    out = []
    for d in docs:
        out += coproduct_findings_doc(d, rows, tables)
    return out


def main():
    docs = list(map(load, sys.argv[1:5]))
    tags = ("spec", "impl", "xview1", "xview2")
    rows, tables = merge(docs)
    findings = equation_findings(docs, tags, rows, tables)
    findings += coproduct_findings(docs, rows, tables)
    print("\n".join(findings) if findings else "silent: 0 findings")
    sys.exit(1 if findings else 0)


if __name__ == "__main__":
    main()

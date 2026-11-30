#!/usr/bin/env python3
"""Generate the seeded-defect variants, the benign negative control, and the
CT-vocabulary-stripped decoration corpus for the catherine-abx falsification
program, from the canonical corpus at notes/falsification/.

Deterministic: each seeded variant is the canonical parent document with
exactly the registered cell edit(s) applied -- nothing else. Run from the
repo root: python3 fixtures/falsification/gen_variants.py
"""
import copy
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NOTES = ROOT / "notes/falsification"
FIX = ROOT / "fixtures/falsification"

GLOSSARY = (
    " || glossary note (impl view only): person row p_mobile is a synonym of"
    " p1 -- the same engineer under the mobile-team alias; the spec view's"
    " glossary does not carry the alias."
)


def load(p):
    return json.loads((ROOT / p if not str(p).startswith("/") else Path(p)).read_text())


def dump(doc, p):
    (FIX / p if not str(p).startswith("/") else Path(p)).write_text(
        json.dumps(doc, indent=2, ensure_ascii=False) + "\n")


def edit_cell(doc, table, key, new):
    """One cell edit; refuses silently-absent keys so a typo cannot no-op."""
    assert key in doc["instance"]["tables"][table], (table, key)
    doc["instance"]["tables"][table][key] = new


def add_row(doc, obj, row):
    assert row not in doc["instance"]["rows"][obj], (obj, row)
    doc["instance"]["rows"][obj].append(row)


def seed_d1(impl):
    """Round-trip drift: the impl view's abstraction table drifts at c2."""
    d1 = copy.deepcopy(impl)
    edit_cell(d1, "abstract", "c2", "c3")
    return d1, [("seeds/d1-impl-view-drift.ct.json", d1)]


def seed_d2(impl):
    """Runtime transition violation: post != next pre at t2."""
    d2 = copy.deepcopy(impl)
    edit_cell(d2, "post", "t2", "staging")
    return d2, [("seeds/d2-impl-view-transition.ct.json", d2)]


def seed_d3(impl):
    """Skipped boundary class: d_hotfix used but never a declared channel."""
    d3 = copy.deepcopy(impl)
    add_row(d3, "DeployTarget", "d_hotfix")
    edit_cell(d3, "target", "t3", "d_hotfix")
    return d3, [("seeds/d3-impl-view-hotfix.ct.json", d3)]


def seed_d4(impl):
    """Provenance contradiction: impl claims c3 is owned by p1, spec by p2."""
    d4 = copy.deepcopy(impl)
    edit_cell(d4, "impl_owner", "c3", "p1")
    return d4, [("seeds/d4-impl-view-owner.ct.json", d4)]


def seed_negctrl(impl, spec):
    """Benign negative control: an undeclared glossary synonym row.

    The synonym row is declared in BOTH views (the glue requires shared
    objects' row sets to agree) and referenced by nothing; the glossary
    prose records it in the impl view only. No declared claim covers alias
    coverage, so the host must report nothing -- never a violation.
    """
    nc_i = copy.deepcopy(impl)
    add_row(nc_i, "Person", "p_mobile")
    nc_i["schema"]["equations"][0]["rationale"] += GLOSSARY
    nc_s = copy.deepcopy(spec)
    add_row(nc_s, "Person", "p_mobile")
    return nc_i, [("negctrl/negctrl-impl-view-alias.ct.json", nc_i),
                  ("negctrl/negctrl-spec-view-alias.ct.json", nc_s)]


def write_canonical_variants():
    impl = load("notes/falsification/impl-view.ct.json")
    spec = load("notes/falsification/spec-view.ct.json")
    out = []
    for fn in [seed_d1, seed_d2, seed_d3, seed_d4]:
        _, pairs = fn(impl)
        out.extend(pairs)
    _, pairs = seed_negctrl(impl, spec)
    out.extend(pairs)
    return out


def rephrase(doc):
    """Strip the CT vocabulary from every rationale (decoration corpus)."""
    for eq in doc["schema"].get("equations", []):
        for key, val in PLAIN_RATIONALES.items():
            if eq["rationale"].startswith(key):
                eq["rationale"] = val
                break
        else:
            raise AssertionError(eq["rationale"][:60])


def write_decoration_corpus():
    for name in ["spec-view", "impl-view", "audit-view",
                 "xview-roundtrip", "xview-provenance"]:
        doc = load(f"notes/falsification/{name}.ct.json")
        rephrase(doc)
        dump(doc, f"decoration/{name}.ct.json")


def decorate_variant(seeded, out):
    """Same registered variant, prose stripped (decoration corpus)."""
    doc = copy.deepcopy(seeded)
    rephrase(doc)
    dump(doc, out)


DECORATION_SEEDS = {
    "seed_d1": "d1-impl-view-drift.ct.json",
    "seed_d2": "d2-impl-view-transition.ct.json",
    "seed_d3": "d3-impl-view-hotfix.ct.json",
    "seed_d4": "d4-impl-view-owner.ct.json",
}


def write_decoration_variants():
    impl = load("notes/falsification/impl-view.ct.json")
    for fn in [seed_d1, seed_d2, seed_d3, seed_d4]:
        seeded, _ = fn(impl)
        decorate_variant(seeded,
                         f"decoration/seeds/{DECORATION_SEEDS[fn.__name__]}")
    nc_i, nc_pairs = seed_negctrl(impl, load("notes/falsification/spec-view.ct.json"))
    decorate_variant(nc_i, "decoration/negctrl-decorated-impl-view-alias.ct.json")
    decorate_variant(nc_pairs[1][1], "decoration/negctrl-decorated-spec-view-alias.ct.json")


PLAIN_RATIONALES = {
    "SEAM spec-side round trip: the implementation's realization of a change, abstracted back, is the change itself (source: charly/eco-views corpus view-pair spec<->impl, transcript kimi/1a1dee7a; one-sided-empty identity spelling per the vendored precedent notes/identity-arrows-evidence/adjunction.ct.json eq-5)":
    "seam rule (spec side): applying the implementation's mapping for a change and then mapping back returns the same change (source: charly/eco-views corpus view-pair spec<->impl, transcript kimi/1a1dee7a)",
    "SEAM spec-side core preservation: the round trip preserves the spec's core classification (source: charly/eco-views corpus, transcript kimi/1a1dee7a; vendored spelling eq-6)":
    "seam rule (spec side): the two-way mapping leaves every change's spec-side must/impl classification unchanged (source: charly/eco-views corpus, transcript kimi/1a1dee7a)",
    "SEAM impl-side round trip: a change realized from the implementation's abstraction is the change itself (source: charly/eco-views corpus, transcript claude/b417f19b; vendored spelling eq-2)":
    "seam rule (impl side): mapping a change into the implementation's terms and back returns the same change (source: charly/eco-views corpus, transcript claude/b417f19b)",
    "SEAM impl-side core preservation: the round trip preserves the impl's core classification (source: charly/eco-views corpus, transcript claude/b417f19b; vendored spelling eq-9)":
    "seam rule (impl side): the two-way mapping leaves every change's impl-side must/impl classification unchanged (source: charly/eco-views corpus, transcript claude/b417f19b; vendored spelling eq-9)",
    "SEAM provenance: both views must name the same accountable owner of record for a change — source: runbook ops/ownership.md §1 (\"the owning team of record is single\") and corpus transcript claude/b417f19b":
    "seam rule (ownership): both views must name the same accountable owner of record for a change — source: runbook ops/ownership.md §1 (\"the owning team of record is single\") and corpus transcript claude/b417f19b",
    "a deployment transition's post stage is the next transition's pre stage — source: runbook ops/release-rollout.md §2 (corpus transcript claude/b417f19b)":
    "a deployment's arrival stage is the departure stage of the next deployment — source: runbook ops/release-rollout.md §2 (corpus transcript claude/b417f19b)",
}


def main():
    canonical = write_canonical_variants()
    write_decoration_corpus()
    write_decoration_variants()
    for path, doc in canonical:
        dump(doc, path)
        print("wrote", path)


if __name__ == "__main__":
    main()

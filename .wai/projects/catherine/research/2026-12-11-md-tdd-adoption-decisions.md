# MD-TDD adoption decisions — catherine-wan (Q4: lens naming)

- **Date:** 2026-12-11
- **Status:** decision record — closes ticket `catherine-wan`
- **Provenance:** research note `2026-12-11-md-tdd-lenses.md` (catitas conv `6b1aadb9`); re-scope section of `2026-12-11-catherine-feature-proposals-from-the-2026-12-09.md`

## Scope after the 2026-12-11 re-scope

`catherine-wan` originally carried four questions. Q1–Q3 (lens granularity in
the process, mutation tooling per runtime, UNKNOWN propagation into `bd`/`wai`
gates) are questions about the *development process*, not catherine's product;
they moved to **charly-vibes/wai** as **`wai-roh2`** — wai owns the TDD → ro5u
pipeline template (`tdd-ro5`, installed as `tdd-ro5u`), so the answers land
there. What stays in catherine is **Q4 — naming**, decided below.

## Decision

**Q4 — what does "lens" mean in catherine?**

Recommendation: keep the shipped meanings; name the newcomer.

- **Keep "rule lens"** (P8; `docs/THEORY.md` §7): rules as subobjects plus a
  resolution policy. An analysis view — findings out, no write-back.
- **Keep "pattern lens"** (the `PatternLens` trait in `catherine-analysis`,
  design-pattern analyses): likewise an analysis view.
- **Call the MD-TDD get/put concept "spec lens"**: `get : S → V`,
  `put : S × V → S` under GetPut/PutGet/PutPut — bidirectional update
  governance between a source of intent and a derived view.
- **Never use bare "lens" for the get/put concept.** In catherine's prose bare
  "lens" always means a one-directional analysis view.

Consequence: the terminology is documentation-only — no rename, no API change;
`PatternLens` and the rule lens stay as shipped in 0.7.1. If/when view
write-back ever lands (P3 in the proposals note, trigger: bogart view
write-back), its governing structure is a spec lens and the docs must say so;
the §7 glossary note added with this decision reserves the term ahead of time.
`wai-roh2`'s "lens" questions refer to the spec lens; the wai ticket carries
that pointer so the two repos don't drift.

VALUE.md gate: this names a term for a *future* capability; it adds no
capability now and widens no constraint language. The pre-registration
obligation on any such capability (H-P1 vs a conventional baseline) is
unchanged.

## Recording in product docs

`docs/THEORY.md` §7 carries a short glossary note stating that the rule lens
and pattern lenses are analysis views, not bidirectional (get/put) lenses, and
that the get/put concept is called a **spec lens**.

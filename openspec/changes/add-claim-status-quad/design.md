# Design: add-claim-status-quad

Decision source: `docs/design/claim-status-quad-2026-12-29.md` (beads
`catherine-25y`). This file records the implementation-level decisions
the note leaves to the wave; the note owns the mapping, the conflict
semantics, and the flip.

## Decision 1 — status lives beside accept, not inside it

`status` is a new pure function over the existing surfaces. `Decision`
keeps three arms; `ClaimStatus` keeps three arms; neither embeds the
other. Rationale: `accept` is the vgp acceptance law's subject (it must
distribute over conjunction); `status` classifies records for reporting
and deliberately does not distribute (conflict does not — the note's
composition example). Merging them would either tax the acceptance law
with reporting concerns or fork two acceptance paths.

## Decision 2 — conflict requires a required-source confirmation

`Conflict ⇔ accept == Rejected ∧ ∃ s ∈ requires_sources: s ∈ confirmed`.
Two rejections distinguished: disagreement on record (conflict) versus
denial without any confirmation (unknown). The required-set scoping is
the authority table's semantics — sources outside `requires_sources`
never contribute to acceptance (vgp), so they never contribute to
status either. Red test pins both arms beside the accept agreement rows.

## Decision 3 — the vacuity warning rides the warnings channel, not findings

The envelope already carries `warnings: []`; the row's limitation is
literally "checks clean with no warning". A warning keeps the exit-code
ladder intact (0 clean — zero findings; the documented contract stays
true) and keeps `EpistemicLabel::Unknown` reserved for the analysis
layer as its type documents. Shape: one warning per vacuous accepted
equation, `eq-N` canonical id (declaration order, same renderer the
violation path uses), sorted with the envelope's existing warning
order; text pinned by the red test:

```text
equation eq-0 evaluated over zero rows — no comparison executed
```

`data.scope` is unchanged (it already counts what the warning names).

## Decision 4 — the flip is a landing task, one cell plus one observation

The flip edits `docs/ref/expressibility-dispositions.md` in the commit
that lands the warning: Disposition `gap` → `closed`; Verified HEAD
observation rewritten to the new envelope (exit 0, findings `[]`,
warnings naming `eq-0`, `data.scope.equations_over_zero_rows: 1`);
Sealing evidence names this spec, the red test
(`crates/catherine-cli/tests/expressibility_gaps/` case
`zero_rows_instance` asserting the warning), and the design note. The
runner parses cells 1 and 5 only, so the prose cells are free to carry
the evidence. The suite must be green with the flipped row — a `closed`
row asserting the old silence fails it (protocol, both directions).

## Decision 5 — stub-then-gate sequencing (vgp pattern)

The spike lands `ClaimStatus`/`status` as `todo!` stubs with
`#[ignore]`d red tests (tree green, gate red by intent). The wave
un-ignores in order: classification law first (authority), vacuity
warning second (cli), flip last (docs + suite green together). Each
step keeps the previous steps' tests green — the gate widens, never
resets.

## Risks

- Warning-text churn would break the flipped row's observation cell;
  the exact string is pinned by the red test before the flip lands.
- `equations_over_zero_rows` counts equations whose *domain* is empty;
  a one-sided-empty (identity-form) equation's domain comes from the
  non-empty side — the warning must use the same compiled domain the
  scope counter uses (`EngineSchema::compile`), or the count and the
  warning can disagree. Both read one surface, by construction.

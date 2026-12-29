# Change: Add the claim status quad — established/unknown/conflict with refuted unrepresentable

> Beads: `catherine-25y` · design note:
> `docs/design/claim-status-quad-2026-12-29.md` · source: Claude session
> 98fe9118 t3 (retrieval `catitas show 98fe9118`) · sibling spike:
> `catherine-g8z` (SQL check emitter; shares the triad vocabulary, not code)

## Why

The serving layer needs one status on every answer — established,
refuted, unknown, conflict — where refuted requires a declared-complete
source and conflict names sources that disagree. Catherine's kernel
carries the weight vocabulary (`EpistemicLabel`, the vgp acceptance
surface `Decision`/`ClaimSupport`) but cannot answer "what may be
concluded about this claim": a held fact is silence, a rejection is
indistinguishable from exhaustion, and a zero-row evaluation looks
identical to a genuine pass. Importing the quad verbatim would let
silence impersonate a negative result — the transcript's own rule is
that "not true" is only allowed when nothing could still be loaded.
The mapping pins the triad catherine can honestly name and leaves
refuted unrepresentable kernel-side.

## What Changes

- New `ClaimStatus { Established, Unknown, Conflict }` and
  `status(rule, support)` in `rule_lens::authority` — `accept` refined
  by one recorded bit; `ClaimSupport`, `AuthorityRule`, `Decision`,
  `accept`, `conjunction` unchanged; no `Refuted` arm (type-level
  invariant).
- Check-surface vacuity diagnostic: when the check walk executes
  accepted equations whose domain binds zero rows
  (`data.scope.equations_over_zero_rows > 0`), the envelope carries a
  deterministic warning naming each vacuous equation (canonical
  `eq-N` ids, sorted; exit stays 0 — a non-answer is never a failure).
- Expressibility flip: `vacuous-clean-instances` flips `gap` →
  `closed` in the same change — observation cell updated to the new
  envelope, sealing evidence naming this spec and its red test.

## Impact

- Affected specs: `claim-status` (new capability, delta below).
- Affected code: `crates/catherine-core/src/rule_lens/authority.rs`
  (+~40 lines), `crates/catherine-core/tests/claim_status_red.rs`
  (un-ignored), the check emit path (warning channel),
  `crates/catherine-cli/tests/expressibility_gaps/` runner table (one
  row), `docs/ref/expressibility-dispositions.md` (one row, per
  protocol).
- Non-goals: no serde encoding, no sixth finding kind, no
  `EpistemicLabel` change, no declared-complete surface (serving-side
  concern), no keys/coproducts/pullbacks vacuity widening.

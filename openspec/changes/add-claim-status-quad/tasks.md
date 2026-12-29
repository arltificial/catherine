# Tasks: add-claim-status-quad

One red→green→refactor arc per phase (beads `catherine-25y`; TDD per
repo policy — every task lands its failing test first). Regression
suites: `cargo test` (core findings/hegel/authority suites), the
expressibility gap suite. Definition of done: all three phases green,
spec `add-claim-status-quad` validated `--strict`, flip committed in
the same change.

## Phase 1 — claim status classification (kernel)

- [ ] 1. Un-ignore and green `crates/catherine-core/tests/claim_status_red.rs`:
      implement `ClaimStatus` and `status(rule, support)` in
      `rule_lens::authority` per the classification law — Established ⇔
      `accept == Accepted` (including the empty-required vacuous rule);
      Conflict ⇔ `accept == Rejected` ∧ some required source confirmed;
      Unknown otherwise. Tests pin: all-confirmed → Established;
      s1-confirmed+s2-denied → Conflict (and `accept == Rejected`);
      denied-only → Unknown (and `accept == Rejected`); all-silent →
      Unknown (and `accept == Untested`); conflict non-distribution
      over `conjunction`; established distribution.
- [ ] 2. Export `ClaimStatus` and `status` from `rule_lens::mod` beside
      the vgp re-exports; no serde encoding, no `Refuted` variant
      (type-level invariant; a doc comment on the enum states it).

## Phase 2 — check-surface vacuity warning

- [ ] 3. RED: extend the `zero_rows_instance` expressibility-gap case
      expectation to the new envelope (warning present) — the case
      fails against HEAD's clean silence.
- [ ] 4. GREEN: emit the vacuity warning on the check path when
      `scope.equations_over_zero_rows > 0`, one deterministic warning
      per vacuous accepted equation (canonical `eq-N`, sorted, exact
      text per design Decision 3), exit stays 0; the warning derives
      its equations from the same compiled surface the scope counter
      reads.
- [ ] 5. Golden/regression: `crates/catherine-core/tests/golden`
      zero-rows envelope updated; findings/hegel suites green.

## Phase 3 — expressibility flip (protocol)

- [ ] 6. Flip `vacuous-clean-instances` in
      `docs/ref/expressibility-dispositions.md` per the documented
      protocol and design Decision 4: Disposition → `closed`,
      observation cell rewritten to the new envelope, sealing evidence
      naming this spec, the gap-suite case, and the design note.
- [ ] 7. Full expressibility suite green with the flipped row;
      `openspec validate add-claim-status-quad --strict`; `ah check`.

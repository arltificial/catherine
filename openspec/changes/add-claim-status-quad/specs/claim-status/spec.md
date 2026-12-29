# claim-status delta

## ADDED Requirements

### Requirement: Claim records classify into the status triad

The kernel SHALL classify every `(AuthorityRule, ClaimSupport)` pair
into `ClaimStatus` with exactly three constructible arms —
`Established`, `Unknown`, `Conflict` — per the classification law:
`Established` iff `accept` returns `Accepted`; `Conflict` iff `accept`
returns `Rejected` with some required source confirmed; `Unknown`
otherwise. A `Refuted` arm SHALL NOT exist.

#### Scenario: disagreement reports conflict, not rejection

- **WHEN** a claim's required sources record one confirmation and one
  denial (e.g. s1 confirmed, s2 denied)
- **THEN** `status` returns `Conflict` while `accept` returns
  `Rejected`

#### Scenario: a denial without completeness is unknown

- **WHEN** a required source is recorded denied and no required source
  is recorded confirmed
- **THEN** `status` returns `Unknown` — never a refuted or
  exhausted-negative status, because other sources may still be loaded

#### Scenario: silence and establishment follow the acceptance law

- **WHEN** every required source is silent
- **THEN** `status` returns `Unknown` and `accept` returns `Untested`
- **WHEN** every required source is confirmed
- **THEN** `status` returns `Established` and `accept` returns
  `Accepted`

#### Scenario: the vacuous rule establishes despite outside denial

- **WHEN** a rule's `requires_sources` is empty and some source is
  recorded denied without being required
- **THEN** `accept` returns `Accepted` and `status` returns
  `Established` — stances of sources outside the required set never
  contribute (the red gate's law-table row 5)

#### Scenario: conflict does not distribute over conjunction

- **WHEN** claim A's record conflicts (s1 confirmed, s2 denied) and
  claim B's record confirms s2 only, and the records compose via
  `conjunction`
- **THEN** `status(A)` is `Conflict` and `status(A ∧ B)` is `Unknown`
  (the composed record denies without any confirmation)

### Requirement: Zero-row evaluations are visible as non-answers

The check surface SHALL emit a deterministic warning for every accepted
equation whose domain binds zero rows, so a vacuous evaluation can
never serialize as a silent pass. The warning SHALL name the equation
by its canonical `eq-N` id, SHALL be sorted with the envelope's
existing warning order, SHALL NOT change the exit code, and SHALL
derive its set from the same compiled surface the
`data.scope.equations_over_zero_rows` counter reads.

#### Scenario: a zero-row instance stops checking clean in silence

- **WHEN** `catherine check zero_rows_instance.ct.json` runs (one
  accepted equation, empty instance)
- **THEN** the envelope exits 0 with `findings: []` and carries a
  warning naming `eq-0` evaluated over zero rows, with
  `data.scope.equations_over_zero_rows: 1`

#### Scenario: a non-vacuous check stays warning-free

- **WHEN** every accepted equation's domain binds at least one row
- **THEN** the envelope carries no vacuity warning and
  `data.scope.equations_over_zero_rows` is `0`

### Requirement: The vacuous-clean-instances disposition row flips with the capability

The expressibility-dispositions row `vacuous-clean-instances` SHALL
flip `gap` → `closed` in the same change that lands the vacuity
warning, per the documented flip protocol: the Verified HEAD
observation cell rewritten to the new envelope, the Disposition cell to
`closed`, and the Sealing evidence naming this spec, the gap-suite
case, and the design note. The executable suite SHALL pass with the
flipped row in both directions.

#### Scenario: the flipped row's case asserts the new envelope

- **WHEN** the expressibility gap suite runs after the flip
- **THEN** the `zero_rows_instance` case asserts the warning-carrying
  envelope against the `closed` row and passes; a regression to silent
  cleanliness fails the suite

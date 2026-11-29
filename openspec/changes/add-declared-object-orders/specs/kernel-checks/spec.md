# kernel-checks delta

## ADDED Requirements

### Requirement: an object MAY declare a row order

A document MAY declare, per object, the subobject whose rows are
refinements, using the existing predicate or arrow-agreement grammar. A
document that declares no order SHALL be unchanged in canonical bytes,
hash, and findings.

#### Scenario: a declared order is inert for documents that do not use it

- **WHEN** a document declares no `schema.orders` entry
- **THEN** its canonical bytes and hash SHALL be identical to the
  pre-change value
- **AND** the run SHALL emit no new findings

#### Scenario: a malformed order is a labeled error

- **WHEN** an order names an undeclared object, or its subobject is
  ill-typed
- **THEN** the run SHALL fail at that node with a labeled error and a
  remediation hint
- **AND** SHALL NOT emit a finding

### Requirement: closure laws are executed over the declared order

For a declared closure arrow `cl: O→O` over an object with a declared
order, `check` SHALL verify idempotence, extensiveness, and
monotonicity, each with its own witness.

#### Scenario: extensiveness names the row that leaves the subobject

- **WHEN** a row of the declared subobject maps under `cl` to a row
  outside it
- **THEN** the run SHALL emit one finding naming `cl`, the row, and both
  sides

#### Scenario: monotonicity names the unordered pair

- **WHEN** two rows are ordered and their images under `cl` are not
- **THEN** the run SHALL emit one finding naming the pair and both
  images

### Requirement: a Galois connection is declarable and both implications run

A document MAY declare a pair `f: A→B`, `g: B→A` as a connection; each
implication SHALL be checked over the instance with its own witness.

#### Scenario: a one-sided failure is reported as one-sided

- **WHEN** `f(a) ≤ b` holds but `a ≤ g(b)` does not, for some rows
- **THEN** the run SHALL emit exactly one finding for that implication,
  naming the rows and both sides
- **AND** SHALL NOT report the converse implication as failing

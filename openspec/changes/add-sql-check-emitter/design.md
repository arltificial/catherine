# Design: add-sql-check-emitter

Decision source: `docs/design/sql-check-emitter-2026-12-29.md` (beads
`catherine-g8z`). This file records the implementation-level decisions;
the note owns the contract, the triad, the parity table, and the red
shape.

## Decision 1 — the emitter reuses the compiled kernel surfaces, never re-derives

Domains, canonical fact ids (`eq-N`), and row orders come from the same
compiled schema the check walk uses (`EngineSchema::compile` and the
instance compilation), so emitted ids and domains agree with every
kernel render byte-for-byte. The emitter runs the kernel parse/build
first and refuses with the kernel's labeled errors — path
well-formedness is never re-implemented in SQL.

## Decision 2 — arrow functionality is DDL, everything else is a query

`PRIMARY KEY (src)` on each arrow table executes aspect functionality
at load time. Foreign keys are deliberately omitted: an unresolvable
endpoint must surface as an `untested` row (dangling is a finding, exit
4 semantics), not abort the load. Keys, coproducts, and pullbacks are
queries because SQLite constraints cannot express cross-table
coverage, disjointness, or universal-property verdicts without
triggers, and triggers are runtime behavior the contract excludes.

## Decision 3 — proposed constraints are listed, not evaluated

The report carries `proposed` rows naming each proposed constraint
(family + canonical id) and emits no query. A proposed fact is a
question under review (`hypothesized`), and the transcript's triad
classifies accepted claims only — the same boundary the sibling
`add-claim-status-quad` spec draws for the quad.

## Decision 4 — the parity test is the gate, embedded SQLite is dev-only

`rusqlite` joins as a dev-dependency of the workspace's test target
only. The gate: for each pinned fixture, run kernel `check`, run the
emitted script through embedded SQLite, and assert the design note's
parity table row by row — including the red fixture's flagged
`RecitalClaim#0` with `lhs`/`rhs` equal to the kernel witness values.
The gate un-ignores `emit_sql_red.rs`; it stays red until both the
emitter and the fixture pins land.

## Decision 5 — fixture pinning follows the corpus discipline

The two aleandro documents are copied into
`crates/catherine-cli/tests/fixtures/emit_sql/` (base and red) with
their source digests recorded in
`crates/catherine-cli/tests/fixtures/emit_sql/DIGESTS.sha256`; the
pinned input is the
format-1.6 base document, and the red variant carries the seeded
citation mismatch. Copies, not references: the emitter's gate must run
on any checkout without the sibling workspace.

## Decision 6 — sections are banner-marked for external consumers

`SCHEMA` / `DATA` / `CHECKS` start with deterministic comment banners
so a consumer can split the script and run `SCHEMA` + `CHECKS` against
a store whose tables are materialized from its own data (bogart
serving, aleandro grounding). The emitter defines the target shape and
ships no importer; the consumer's profile owns the mapping.

## Risks

- Witness-value escaping: row ids are arbitrary strings; the quoting
  rule (identifiers double-quoted verbatim, literals single-quoted
  with doubling) is pinned by a determinism test that round-trips an
  id containing quotes through emission and execution.
- Aggregation drift: the fails > untested > holds precedence must be
  evaluated per fact after all rows contribute; the parity test's
  dangling-row case (a fact with both a failing row and an untestable
  row) pins that `fails` wins.
- Scope creep into migration/analysis surfaces: the emitter compiles
  one accepted-constraint walk of one document; anything beyond the
  four families or multi-document composition is a separate change.

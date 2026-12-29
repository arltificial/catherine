# Change: Add the SQL check emitter — .ct.json facts as SQLite checks

> Beads: `catherine-g8z` · design note:
> `docs/design/sql-check-emitter-2026-12-29.md` · source: Claude session
> 98fe9118 t2 (retrieval `catitas show 98fe9118`) · sibling spike:
> `catherine-25y` (claim status triad vocabulary)

## Why

Bogart serving-side validation and aleandro grounding execute facts
over SQLite stores but cannot import the Rust kernel, so catherine's
path-equation facts — the checks that exposed the pilot's
citation-format mismatches (per-record rules miss cross-source
disagreements) — have no SQL-native form. The transcript's reporting
rule (holds/fails/untested per fact, "because no comparison can look
like success") needs a deterministic compiler from the document model
to vanilla SQLite, with verdicts that agree with the kernel's own
classification.

## What Changes

- New `catherine-core::emit_sql::emit_sql(&Model) -> String`: static
  codegen into one SQLite script — `SCHEMA` (object + arrow tables,
  arrow functionality as `PRIMARY KEY (src)`, the report table),
  `DATA` (the declared instance, canonical order), `CHECKS` (one query
  per accepted fact across equations, keys, coproducts, pullbacks;
  proposed constraints listed, not evaluated), ending in a
  deterministic verdict `SELECT`.
- New CLI surface `catherine emit-sql <model>` (stdout).
- Verdict triad with aggregation precedence fails > untested > holds
  and the vacuity rule: a zero-row domain reports `untested`, never
  `holds`.
- Parity gate: embedded SQLite (dev-dependency only) executes the
  emitted script for the two pinned aleandro norm-mutation fixtures;
  verdicts must match the kernel's classification (base: all holds;
  red: `eq-0` fails at `RecitalClaim#0` with the kernel's witness
  values).
- Determinism gate: repeated emission is byte-identical.

## Impact

- Affected specs: `sql-check-emitter` (new capability, delta below).
- Affected code: `crates/catherine-core/src/emit_sql.rs` (implement the
  stub), `crates/catherine-core/src/lib.rs` (already wired by the
  spike), `crates/catherine-cli/src/` (new `emit-sql` subcommand),
  `crates/catherine-core/tests/emit_sql_red.rs` (un-ignore), fixture
  copies of the two pinned aleandro documents with recorded digests,
  workspace `Cargo.toml` (rusqlite as dev-dependency only).
- Non-goals: no runtime kernel in emitted SQL, no runtime SQLite in
  catherine, no second SQL dialect, no new finding kinds, no external
  store mapping policy, no multi-document composition.

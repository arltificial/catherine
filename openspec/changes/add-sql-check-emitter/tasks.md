# Tasks: add-sql-check-emitter

One red→green→refactor arc per phase (beads `catherine-g8z`; TDD per
repo policy). Regression suites: `cargo test` (cli + analysis
query_parity per the ticket note), `just ci`. Definition of done: both
parity gates green, determinism test green, `openspec validate
add-sql-check-emitter --strict`, `ah check`.

## Phase 1 — pins and gate scaffolding

- [ ] 1. Pin the fixtures: copy `norm_mutation_schema.ct.json` (base,
      format 1.6) and `norm_mutation_schema_red.ct.json` (seeded
      citation mismatch) into
      `crates/catherine-cli/tests/fixtures/emit_sql/`, recording the
      source digests in
      `crates/catherine-cli/tests/fixtures/emit_sql/DIGESTS.sha256`
      (one `sha256sum` line per pinned file; design Decision 5).
- [ ] 2. Add `rusqlite` as a dev-dependency (workspace test target
      only) and un-ignore `crates/catherine-core/tests/emit_sql_red.rs`:
      RED — the parity assertions fail against the `todo!` stub.
- [ ] 3. Record the kernel-side expectations as the gate's oracle:
      run `catherine check` on both fixtures and pin the findings
      (base: exit 0; red: exit 3, `eq-0` violation at `RecitalClaim#0`,
      witness `lhs`/`rhs`) in the test constants.

## Phase 2 — emitter core (SCHEMA + DATA)

- [ ] 4. GREEN for emission: implement `emit_sql` SCHEMA and DATA
      sections — object tables, arrow tables with `PRIMARY KEY (src)`,
      the report table, banner markers, instance inserts in canonical
      order, the documented quoting rules — the red test's
      structural assertions pass (sections, tables, no FKs).
- [ ] 5. Refusal path: object/arrow name collision and
      parse/build rejection return the kernel's labeled errors (exit
      1 at the CLI); a test pins the collision refusal with a
      colliding fixture.

## Phase 3 — checks and the triad (CHECKS)

- [ ] 6. GREEN for verdicts: one query per accepted fact — equations
      (domain rows, both path sides via chained joins), keys (tuple
      grouping), coproducts (coverage + disjointness), pullbacks
      (commutes/covers/unique); proposed constraints listed, not
      evaluated; aggregation precedence fails > untested > holds; the
      vacuity rule (zero-row domain → `untested`); final deterministic
      `SELECT`.
- [ ] 7. Parity GREEN: the red test's embedded-SQL execution matches
      the kernel oracle on both fixtures — base all `holds` (with the
      coproduct verdict), red `eq-0` `fails` at `RecitalClaim#0` with
      the kernel witness values.

## Phase 4 — CLI, determinism, gates

- [ ] 8. Wire `catherine emit-sql <model>` (stdout, exit ladder: 0 on
      emission, 1 labeled refusal); determinism test: two emissions
      byte-identical within one process, byte-identical across two
      independent `catherine emit-sql` processes (run both, diff the
      bytes), and a round-trip of an id containing quotes.
- [ ] 9. Full gates green: `cargo test` (cli + analysis query_parity),
      `just ci`; `openspec validate add-sql-check-emitter --strict`;
      `ah check`.
- [ ] 10. Vocabulary cross-check: one assertion test pinning the
      report triad to the claim-status arms — `holds` ↔
      `ClaimStatus::Established`, `fails` ↔ `ClaimStatus::Conflict`,
      `untested` ↔ `ClaimStatus::Unknown` — so the two vocabularies
      the design notes declare shared cannot drift apart
      (rule-of-5 DRAFT-001; the mapping prose lives in
      `docs/design/sql-check-emitter-2026-12-29.md` §The verdict
      triad).

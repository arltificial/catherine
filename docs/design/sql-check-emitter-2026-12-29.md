# The SQL check emitter — .ct.json facts as SQLite checks (beads `catherine-g8z`)

Purpose: pin the design for a deterministic emitter that compiles a
catherine model document into SQLite — tables and constraints from the
schema, one query per accepted fact, and a per-fact verdict of holds,
fails, or untested — so bogart serving-side validation and aleandro
grounding can execute catherine facts without importing the kernel.

Responsibilities: fix the emission contract (sections, ordering,
quoting, identifiers), the verdict triad and its aggregation precedence,
the vacuity rule (no comparison may look like success), the parity
contract against the kernel's own findings, and the pinned red shape on
the aleandro norm-mutation fixtures.

Rationale: the pilot behind this spike (Claude session 98fe9118, turn
2; retrieval `catitas show 98fe9118`) compiled an olog to SQLite checks
and exposed citation-format mismatches — the gazette writes "9/2025",
the food code "09/2025", so the two spellings resolve to different rows
— that per-record rules miss and path equations catch. The consumers of
that check family (bogart's serving store, aleandro's extractors) are
Python/SQL processes; they cannot link a Rust kernel. The transcript's
reporting rule — holds, fails, untested, "because no comparison can
look like success" — is exactly the honesty catherine's check surface
enforces with `data.scope`, and the emitter carries it into the SQL
world.

Date: 2026-12-29. Scope: an `emit_sql` module in
`crates/catherine-core` (stubbed this spike, red-gated by
`crates/catherine-core/tests/emit_sql_red.rs`), a `catherine emit-sql`
CLI surface, and pinned fixture copies; the implementation lands via
the opened spec `add-sql-check-emitter`.

## Problem

Three facts define the gap. First, cross-source agreement is a path
equation, not a per-record rule: the pilot's amendment-path fact failed
2 of 2 as printed and held only after citation standardisation — a
per-record rule never compares two sources, so it cannot even see the
mismatch. Second, the consumers live outside Rust: bogart validates
records in its serving store, aleandro grounds its extraction outputs;
neither imports the kernel. Third, silence is ambiguous: an executed
comparison that finds nothing and a comparison that never ran serialize
the same way unless the report distinguishes them — the triad's
"untested" arm exists precisely so a gap cannot wear a pass.

## The contract

Deterministic static codegen, one direction:

- **Input**: a model document that parses and builds under the kernel
  (the emitter rejects what `catherine check` rejects, with the same
  labeled errors, before emitting). The pinned consumer input is
  `../aleandro/models/norm_mutation_schema.ct.json`, format 1.6.
- **Output**: one SQLite script with three banner-marked sections, in
  order — `SCHEMA`, `DATA`, `CHECKS` — ending in one deterministic
  `SELECT` over the report table. Vanilla SQLite dialect: no
  extensions, no kernel, no generated columns beyond the documented
  set.
- **Determinism**: emitting twice yields byte-identical text. Every
  order is canonical (declaration order for families, the compiled
  canonical ids for facts, id-sorted rows for data); no timestamps, no
  environment reads, no `HashMap` iteration anywhere in the emitter.

## Emission layout

**SCHEMA** — from the schema section, in declaration order:

- one table per object: `CREATE TABLE "<object>" (id TEXT PRIMARY KEY);`
- one table per arrow: `CREATE TABLE "<arrow>" (src TEXT NOT NULL,
  tgt TEXT NOT NULL, PRIMARY KEY (src));` — an aspect is functional
  (Spivak's rule of good practice), and `PRIMARY KEY (src)` is that
  rule executed as a constraint. Deliberately **no foreign keys**:
  an unresolvable endpoint is a dangling finding at check time, not a
  load error, and a `dangling` must stay reportable (exit 4 semantics)
  rather than abort the load.
- the report table: `fact_report (fact TEXT, status TEXT, subject
  TEXT, lhs TEXT, rhs TEXT)`.

**DATA** — from the instance: rows per object, then entries per arrow
table, all in canonical order, ids as single-quoted literals.

**CHECKS** — one query per **accepted** fact; accepted constraints of
every family the document declares:

- **Equations** (the transcript's facts): for the equation's compiled
  domain object, enumerate its rows and evaluate both path sides via
  chained joins; each row contributes `holds` (both sides resolve and
  agree), `fails` (both resolve and differ — the witness is the row id
  and both values), or `untested` (either side fails to resolve — a
  dangling cell on the path). An identity-form equation (one side
  empty, `id_<object>` spelling) evaluates against the engine's
  domain — the same compiled surface the kernel uses, so ids agree.
- **Keys**: one query grouping the object's rows by the key's arrow
  tuple; a group with two or more rows contributes `fails` with the
  colliding rows (ascending), otherwise `holds` (or `untested` on an
  empty domain, per the vacuity rule).
- **Coproducts**: two queries — coverage (a sum row with no injection
  image `fails`) and disjointness (a sum row with two or more images
  `fails`); exactly one image is `holds`; an empty sum object is
  `untested`.
- **Pullbacks**: three queries — commutes (an apex row whose two
  composites differ `fails`), covers (a cospan-image pair with no apex
  row `fails`), unique (two apex rows sharing both projections
  `fails`).
- **Proposed** constraints are questions, not statuses: the report
  lists them (`proposed` rows in the fact report) and emits no query —
  matching the kernel's label discipline (`hypothesized` stays outside
  the quad; see the sibling note `claim-status-quad-2026-12-29.md`).

The script's final `SELECT` prints `fact_report` ordered by `fact`,
then `subject` — one `sqlite3` invocation yields the full verdict
table.

**Consumers with external data** run `SCHEMA` + `CHECKS` only and
materialize (or view) their store into the object/arrow tables: bogart
validates its serving store this way, aleandro grounds extractor
outputs. The banner markers make the sections machine-splittable; the
emitter ships no importer and claims no mapping policy — the consumer
owns the profile that puts its rows in the emitted tables.

## The verdict triad and the vacuity rule

Per fact, aggregation precedence is **fails > untested > holds**, and
the vacuity rule caps it: a fact whose domain binds zero rows reports
`untested` and never `holds` — "no comparison can look like success"
(t2), the same rule the kernel's `data.scope.equations_over_zero_rows`
honesty floor enforces and the sibling spec `add-claim-status-quad`
makes visible as a warning on the check surface. The triad shares the
claim-status note's vocabulary: `holds` is the established arm,
`untested` the unknown arm, and `fails` the conflict arm — two
sources (two paths) disagree, evidence carried in `lhs`/`rhs`.

## The parity contract

The emitter is correct when its verdicts agree with the kernel's own
classification on the same document:

| kernel `check` result | emitted verdict |
|---|---|
| `violation` finding, `executed` | `fails`, witness row and values as `subject`/`lhs`/`rhs` |
| `dangling` finding on a fact's path | `untested` for that row |
| clean, non-vacuous scope | `holds` |
| zero-row domain (`equations_over_zero_rows`) | `untested` |
| parse/build error | no output — the emitter refuses with the same labeled error (exit 1) |

## The red shape (pinned)

Two fixture copies are pinned beside the test suite, with the source
digests recorded:

- **base** — `norm_mutation_schema.ct.json` (format 1.6, 14 objects,
  16 arrows, 1 accepted equation `targetVersion∘versionOf =
  targetPart`, 1 accepted `AfterSide` coproduct): every emitted fact
  reports `holds`; the kernel agrees (exit 0, scope: 2 constraints, 36
  rows — verified at HEAD 2026-12-29).
- **red** — `norm_mutation_schema_red.ct.json`, the seeded variant: its
  accepted equation `reportsOperation∘carriesEffect = claimsEffect` is
  the citation-mismatch shape (the recital claim names one target, the
  operation carries another — the "9/2025" vs "09/2025" family). The
  kernel flags `RecitalClaim#0` (`violation: eq-0 … lhs=OperationTarget#1
  rhs=OperationTarget#0`, exit 3 — verified at HEAD). The emitted
  script must flag exactly that row with those two values, and report
  the fixture's other accepted equation `holds`.

The red test executes the emitted script through an embedded SQLite
(dev-dependency only — catherine itself gains no runtime dependency)
and asserts the parity table above against both fixtures.

## API shape

```text
catherine-core::emit_sql::emit_sql(model: &Model) -> String
catherine emit-sql <model>          # writes the script to stdout
```

Quoting: identifiers are emitted double-quoted, verbatim, always
(`"<object>"`, `"<arrow>"`); string literals single-quoted with `''`
doubling. A document whose object and arrow namespaces collide (an
object named like an arrow) is refused with a labeled error — SQL has
one table namespace, the refusal is deterministic, and no silent
renaming is permitted.

## Anti-goals

- **No runtime kernel in the emitted SQL**: the script is plain
  SQLite; the kernel appears only upstream of emission.
- **No runtime SQLite in catherine**: the emitter produces text; the
  embedded engine is a dev-dependency of the test suite alone.
- **No second dialect, no ORM**: SQLite only; nothing generalizes
  beyond the document's four constraint families.
- **No new finding kinds and no taxonomy change**: the report's triad
  is the claim-status vocabulary, not a sixth kind; parity is tested,
  never assumed.
- **No mapping policy for external stores**: the consumer's profile
  owns where its rows live; the emitter defines the target shape only.

## Edge cases and limitations

- One-sided-empty (identity-form) equations: domain from the non-empty
  side via the compiled schema, exactly the kernel's rule, so `eq-N`
  ids and domains agree with every kernel render.
- Empty objects and empty arrow tables emit `CREATE TABLE` with no
  inserts and drive their facts to `untested` — the vacuity rule, not
  special-cased per family.
- Coproducts with empty summands (the pinned base fixture's
  `AfterSideInline`/`AfterSideAnnexRef`) fall out of the coverage
  join: the occupied summand covers the sum row once — `holds`.
- Multi-document composition is out of scope: the emitter compiles one
  document; a composed check is a composed document's problem, and the
  transcript's per-source profiles (one small olog per source) map to
  one emitted script each.
- The emitter trusts the build: it runs the kernel's parse/build first
  and emits only for documents the kernel accepts, so path
  well-formedness is never re-derived in SQL.

## Public-surface discipline

One module, one public function, appended to the core lib alongside the
other document surfaces; the CLI gains one subcommand. The stub
compiles with a `todo!` body referencing this note, red-gated by
`tests/emit_sql_red.rs` `#[ignore]`d at HEAD (vgp pattern — the tree
stays green while the gate stays red by intent). Implementation,
fixture pinning, and the parity gate land via
`add-sql-check-emitter`.

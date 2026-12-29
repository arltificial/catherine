# sql-check-emitter delta

## ADDED Requirements

### Requirement: The emitter compiles a model document into a deterministic SQLite script

The system SHALL provide `emit_sql` (and the `catherine emit-sql`
surface) that compiles one kernel-built model document into a single
SQLite script with banner-marked `SCHEMA`, `DATA`, and `CHECKS`
sections and a final verdict `SELECT`; the emitted script SHALL be
vanilla SQLite with no runtime kernel dependency, quoting per the
documented rules. Emitting the same document twice SHALL yield
byte-identical text.

#### Scenario: repeated emission is byte-identical

- **WHEN** the same document is emitted twice in one process and
  across processes
- **THEN** the two scripts are byte-identical

#### Scenario: the script shape matches the documented emission layout

- **WHEN** the emitter compiles the pinned base fixture
- **THEN** the script carries the `SCHEMA`, `DATA`, and `CHECKS`
  banners, object and arrow tables with arrow functionality as
  `PRIMARY KEY (src)`, no foreign keys, and the `fact_report` table

#### Scenario: the emitted script runs on vanilla SQLite

- **WHEN** the emitted script is executed by an unmodified SQLite
  engine with no kernel present
- **THEN** it loads the schema and data and produces the verdict
  report without error

### Requirement: Every accepted fact reports holds, fails, or untested

The CHECKS section SHALL evaluate every accepted constraint of every
declared family (equations, keys, coproducts, pullbacks) and report per
fact exactly one of `holds`, `fails`, `untested`, with witness columns
(subject, lhs, rhs) shaped like the kernel's findings. Aggregation
precedence SHALL be fails > untested > holds, and a fact whose domain
binds zero rows SHALL report `untested` and never `holds`. Proposed
constraints SHALL be listed as `proposed` and SHALL NOT be evaluated.

#### Scenario: a cross-source disagreement is flagged with its witness

- **WHEN** the emitted script for the seeded red fixture runs
  (`norm_mutation_schema_red.ct.json`)
- **THEN** the fact `eq-0` (`reportsOperation∘carriesEffect =
  claimsEffect`) reports `fails` with subject `RecitalClaim#0` and
  lhs/rhs equal to the kernel witness values (OperationTarget#1 /
  OperationTarget#0), while the fixture's other accepted equation
  reports `holds`

#### Scenario: a zero-row domain can never look like success

- **WHEN** an accepted fact's domain object has zero rows
- **THEN** that fact reports `untested`, regardless of any other
  fact's verdict

#### Scenario: an unresolvable path is untested, not failing

- **WHEN** one side of an equation cannot resolve on a row (a dangling
  cell on the path)
- **THEN** that row contributes `untested`; if no row fails, the fact
  reports `untested`

### Requirement: Emitted verdicts agree with the kernel's classification

For any document the kernel builds, the emitter's per-fact verdicts
SHALL match the kernel `check` classification: an executed `violation`
is a `fails` carrying the finding's witness values; a `dangling` on a
fact's path makes that row `untested`; a clean non-vacuous scope is
`holds`; a zero-row domain is `untested`. The parity gate SHALL run
the emitted script through embedded SQLite (dev-dependency only) on
the two pinned fixtures.

#### Scenario: the base pinned fixture reports all holds

- **WHEN** the emitted script for `norm_mutation_schema.ct.json`
  (format 1.6) runs and the kernel checks the same document clean
- **THEN** every emitted accepted fact reports `holds` (the equation
  over its four version-bearing targets, the coproduct coverage and
  disjointness verdicts)

#### Scenario: the seeded citation mismatch matches the kernel verdict

- **WHEN** the kernel flags `RecitalClaim#0` on the red fixture (exit
  3) and the emitted script runs
- **THEN** the parity gate passes — the flagged row, its witness
  values, and every other fact's verdict agree with the kernel

### Requirement: The emitter refuses what the kernel refuses, deterministically

The emitter SHALL run the kernel parse/build first and SHALL reject
unbuildable documents with the kernel's labeled errors (CLI exit 1,
no output). A document whose object and arrow namespaces collide SHALL
be refused with a labeled naming-collision error — SQL has one table
namespace, and no silent renaming is permitted.

#### Scenario: an unbuildable document emits nothing

- **WHEN** `catherine emit-sql` is given a document the kernel rejects
- **THEN** the CLI exits 1 with the kernel's labeled error and no
  script bytes on stdout

#### Scenario: a namespace collision is refused, not renamed

- **WHEN** a document declares an object and an arrow with the same
  name
- **THEN** emission fails with a labeled naming-collision error naming
  the identifier

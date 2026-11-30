# migration Specification

## Purpose
The Δ migration axis: reshaping a schema and its instance without
inventing data. Every valued cell that cannot be carried is enumerated as
lost before the migration runs, and the return-identity proof pins what a
round trip must restore.

## Requirements

### Requirement: Δ migration reshapes without inventing
The system SHALL migrate data along a schema map by reindexing (pullback
along Δ), producing instances of the target schema from instances of the
source schema — creating no rows or values that are not present in the
source, and no phantom arrows.

#### Scenario: Faithful reindex
- **WHEN** a source instance is migrated along a schema map
- **THEN** every target value traces to a source value via the map, and
  round-tripping the reindex report accounts for every source row

### Requirement: Data loss is loud, witnessed, and enumerated
The system SHALL report every row or field a migration discards as an
explicit finding carrying the concrete lost element — a migration report
with dropped elements is never presented as clean, and no drop is
silent.

#### Scenario: Lost-data counterexample
- **WHEN** a schema map drops a source object's rows (object absent from
  the target)
- **THEN** the migration emits one lost-data finding per dropped row with
  its identity and values — countable, diff-stable

### Requirement: Unsupported inverses are proven, not discovered in production
The system SHALL analyze Δ round-trips (migrate along map, attempt return
map) and SHALL report a non-invertible round-trip as a proven finding
naming the offending elements — "this mapping cannot be inverted" is a
checkable claim, not a runtime surprise.

#### Scenario: Non-invertible round-trip proven
- **WHEN** Δ′∘Δ is not the identity on some element within the analyzed
  scope
- **THEN** the report proves non-invertibility by exhibiting the element
  whose return differs, labeled `executed`

### Requirement: Σ pushforward sums the source into the target

`migrate --direction sigma` SHALL reindex the instance forward along the
declared `schema_map` by summing, for each target row, the source rows
that reach it. It SHALL report a target row that no source row reaches,
and SHALL report a source row that reaches more than one target row.

#### Scenario: an undelivered target row is a finding

- **WHEN** a target row's fiber under the declared map is empty
- **THEN** the run SHALL emit one `undelivered target row` finding
  carrying the `executed` label
- **AND** the witness SHALL name the target row

#### Scenario: a fanning-out source row is reported once

- **WHEN** one source row reaches three target rows
- **THEN** the run SHALL emit exactly one `duplicated source row` finding
- **AND** the witness SHALL name the source row and all three targets

#### Scenario: existing delta runs keep their bytes

- **WHEN** `migrate` is invoked without `--direction`
- **THEN** its output bytes, findings, and exit code SHALL be identical
  to the pre-change behavior

### Requirement: Π pushforward takes the product and reports invented defaults

`migrate --direction pi` SHALL reindex the instance forward along the
declared `schema_map` by taking the product over each target row's
fiber. Where a fiber is empty the product is the terminal element, so
the run SHALL report the resulting target row as invented.

#### Scenario: an empty fiber invents a row, and the run says so

- **WHEN** a target row's fiber under the declared map is empty
- **THEN** the run SHALL emit one `invented default row` finding
- **AND** the witness SHALL name the target row and state that its fiber
  is empty

#### Scenario: a non-empty fiber is silent

- **WHEN** every target row has at least one source row in its fiber
- **THEN** the run SHALL emit zero `invented default row` findings

#### Scenario: Π does not claim totality

- **WHEN** a document declares a coverage claim such as "every ticket has
  a test"
- **THEN** that claim SHALL be expressible with `keys` and dangling
  findings
- **AND** SHALL NOT be reported through `--direction pi`

### Requirement: two-hop migration equals one-hop migration

With maps `f: A→B`, `g: B→C` and their composite `h: A→C`, migrating
through `f` then `g` SHALL agree with migrating through `h`; the first
disagreement SHALL be a `violation` naming the row and both values.

#### Scenario: a divergent two-hop pipeline is caught

- **WHEN** `h` and `g∘f` disagree on any row or cell
- **THEN** the run SHALL emit one `violation` naming the first differing
  row and both composed values

#### Scenario: an exhausted composition check is not clean

- **WHEN** the composition check reaches its budget
- **THEN** the run SHALL report `unknown` with the exact scope explored
- **AND** SHALL NOT report zero findings as a pass

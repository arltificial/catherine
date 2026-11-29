# migration delta

## ADDED Requirements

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

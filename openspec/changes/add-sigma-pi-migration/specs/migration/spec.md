# migration delta

## ADDED Requirements

### Requirement: Σ pushforward invents rows and says so

`migrate --direction sigma` SHALL reindex the instance forward along the
declared `schema_map`, and SHALL report one finding per target row or
cell it invents when several source rows land on the same target row.

#### Scenario: an invented row is a finding, not a silent merge

- **WHEN** two source rows map to one target row under the declared map
- **THEN** the run SHALL emit one `invented row` finding carrying the
  `executed` label
- **AND** the witness SHALL name the target row and the source rows that
  produced it

#### Scenario: existing delta runs keep their bytes

- **WHEN** `migrate` is invoked without `--direction`
- **THEN** its output bytes, findings, and exit code SHALL be identical
  to the pre-change behavior

### Requirement: Π pushforward reports unwitnessed rows

`migrate --direction pi` SHALL report one `unwitnessed row` finding for
every source row that no target row accounts for.

#### Scenario: an unwitnessed source row fails the run

- **WHEN** a source row has no target counterpart under the map
- **THEN** the run SHALL emit one `unwitnessed row` finding naming that
  source row

#### Scenario: a fully witnessed instance is clean

- **WHEN** every source row has at least one target counterpart
- **THEN** the run SHALL emit zero findings and exit 0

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

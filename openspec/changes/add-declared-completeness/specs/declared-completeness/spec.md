# declared-completeness delta

## ADDED Requirements

### Requirement: The instance declares closed-world row sets

A document MAY declare `instance.completeness`: object names whose
declared row sets are the complete set. The parser SHALL accept the
field at format minor 10, SHALL reject a completeness name that is not a
declared schema object (`syntax_key`), SHALL reject a repeated name
(`duplicate_ident`), and SHALL store the set sorted. Absent or empty
SHALL be `None` on `Model` and omitted from canonical bytes, so every
pre-1.10 document keeps its hash.

#### Scenario: a 1.10 document declares completeness

- **WHEN** a document with `format_version` `1.10` carries
  `instance.completeness` naming declared objects
- **THEN** the document parses and the model carries the sorted set

#### Scenario: an undeclared object is rejected

- **WHEN** `instance.completeness` names an object absent from
  `schema.objects`
- **THEN** parsing fails `syntax_key`, "instance completeness names
  undeclared object", at the offending node

#### Scenario: a repeated name is rejected

- **WHEN** `instance.completeness` lists the same object twice
- **THEN** parsing fails `duplicate_ident`

#### Scenario: pre-1.10 documents keep their identity

- **WHEN** a 1.9 document (or a 1.10 document without the field, or with
  an empty list) is canonically serialized
- **THEN** the canonical bytes are identical to the pre-change bytes

### Requirement: Absence over a declared-complete set is a witnessed disagreement

The agreement surface SHALL report one `Absence` for every row name the
counterpart declares on an object some side declared complete and the
declaring side's row set lacks. An object the counterpart does not
participate in SHALL stay silence. Without declarations the output SHALL
be byte-identical to the pre-change output. Any absence SHALL exit
through the violation class (3).

#### Scenario: the counterpart names a row the complete set lacks

- **WHEN** side A declares object `Frame` complete and side B declares
  a `Frame` row name A lacks
- **THEN** `absences` returns `Absence { entity: Frame, key, declaring_side: A }`
  and the runner exits 3

#### Scenario: both sides declare complete

- **WHEN** both sides declare the same object complete and each names a
  row the other lacks
- **THEN** two absences are reported, one per direction

#### Scenario: the counterpart does not participate

- **WHEN** side A declares `Frame` complete and side B declares no
  `Frame` rows at all
- **THEN** `absences` returns nothing for `Frame`

#### Scenario: no declarations change nothing

- **WHEN** neither document declares completeness
- **THEN** the agree output is byte-identical to the pre-change output

# model-document Specification

## Purpose
The `.ct.json` model document — schema plus instance — and its parser:
a versioned, additive-only format with canonical, input-order-independent
hashing, so every downstream layer consumes one stable artifact.

## Requirements

### Requirement: The model document format is versioned and additive-only
The system SHALL parse `.ct.json` model documents carrying a required
`format_version` field, SHALL accept additive minor versions of the
current major, and SHALL reject unknown major versions with a labeled
error — breaking changes ship as a new extension, never as in-place
mutation of v1 (wild accretion-laws discipline).

#### Scenario: Current major parses
- **WHEN** a `.ct.json` document with `format_version` of the current
  major is parsed and its minor is one this build knows
  (minor <= `KNOWN_MINOR`, currently 9: 1.1 adds `schema_map`, 1.2 adds
  `rule_presentation`, 1.3 adds `schema.keys`, 1.4 adds `instance_map`,
  1.5 adds `schema.coproducts`, 1.6 adds `schema.pullbacks`, 1.7 adds
  identity equation paths, 1.8 adds `schema.orders`, 1.9 adds the
  orders' `connection` field)
- **THEN** parsing succeeds and the document's schema and instance are
  fully represented

#### Scenario: Unknown additive minor is rejected
- **WHEN** a document declares `format_version` of the current major
  with a minor greater than the build's `KNOWN_MINOR`
- **THEN** parsing fails with `unsupported_version` carrying line/column
  of the `format_version` node — never a partial or guessed parse

#### Scenario: Unknown major is rejected
- **WHEN** a document declares a `format_version` major the parser does
  not know, or omits the field
- **THEN** parsing fails with `unsupported_version` carrying line/column
  of the `format_version` node — never a partial or guessed parse

### Requirement: Malformed presentations are rejected with line-accurate errors
The system SHALL reject malformed presentations at parse time —
duplicate or ill-patterned identifiers, equations that are unresolved or
ill-typed, a `status` outside {proposed, accepted}, invalid keys, and
fields the accepted format version does not define — each with the line
and column of the offending JSON node and a stable error code. A parsed
document SHALL never contain a silently-repaired or dropped element. The
rejection classes are pinned by the scenarios below.

#### Scenario: Duplicate identifier
- **WHEN** two objects (or two arrows) share one identifier
- **THEN** parsing fails with `duplicate_ident` pointing at the second
  occurrence, and neither occurrence is stored

#### Scenario: Ill-typed equation
- **WHEN** an equation's lhs and rhs paths have different endpoint
  objects, or any path references an undeclared arrow
- **THEN** parsing fails with `ill_typed_equation` or `unknown_arrow`
  respectively, naming the offending path

#### Scenario: Ill-formed key
- **WHEN** a key's object or arrow is undeclared, an arrow is not
  sourced at the key's object, or its arrow list is empty or repeats a
  name
- **THEN** parsing fails with `invalid_key` at the key's node, naming
  the exact defect

#### Scenario: Unknown field is rejected at its node
- **WHEN** a document declares a field the accepted format version does
  not define — at the top level, in a schema section or declaration, in
  the instance, in an additive section, or in a predicate where the
  field's `kind` does not define it
- **THEN** parsing fails with `unknown_field` carrying the line and
  column of the offending field, and the field is never silently
  dropped: a misspelled key can no longer turn a violated model into a
  clean result. Additive growth happens by minor version, and a minor
  above `KNOWN_MINOR` is already rejected with `unsupported_version`, so
  tolerance inside an accepted version buys no forward compatibility

### Requirement: Dangling references are preserved as values
The system SHALL store every instance arrow value, including unresolved
(`null`) references, as representable values — the parser never drops,
repairs, or errors on a dangling reference at parse time (dangling
classification is a check, not a parse failure).

#### Scenario: Null reference survives parsing
- **WHEN** an instance assigns `null` as an arrow value for a row
- **THEN** the parsed instance carries that value as dangling, and
  canonical serialization round-trips it as `null`

### Requirement: Serialization is canonical and hash-identifiable
The system SHALL serialize parsed documents in canonical sorted order —
byte-identical regardless of input key order — and compute a model
identity as sha256 over the canonical JSON (wild `formats.rs`
discipline), so two files expressing the same model produce equal bytes
and equal hashes. Canonical form SHALL normalize row-id naming (dense
per-object ids in sorted first-reference order).

#### Scenario: Byte-stable across input order
- **WHEN** the same model is written twice with different JSON key
  ordering
- **THEN** canonical serialization of both parses is byte-identical and
  their hashes are equal

#### Scenario: Absent keys are hash-neutral
- **WHEN** a pre-1.3 document carries no `keys` section
- **THEN** its canonical bytes and model hash are identical to the bytes
  and hash it produced before keys existed, and a document that adds keys
  hashes differently; keys serialize in canonical order and an empty key
  list is omitted entirely

#### Scenario: Round-trip preserves the model
- **WHEN** an arbitrary valid model is serialized and re-parsed
  (property test, generated)
- **THEN** the re-parsed model equals the original

### Requirement: A published JSON Schema validates the format's syntactic surface
The system SHALL publish a JSON Schema artifact for `.ct.json` v1
alongside the parser, covering the document's syntactic surface without
the Rust kernel. Semantic checks that cross-reference user declarations
remain kernel-side; the artifact SHALL document this division.

#### Scenario: Editor-side validation
- **WHEN** a `.ct.json` document is validated against the published
  artifact
- **THEN** schema-expressible errors (missing required fields, JSON type
  mismatches, bad `status` enum, ident-pattern violations, duplicate
  array-identifiers, a key with an empty or duplicate `arrows` list) are
  detected without the kernel, and the artifact documents that
  unknown-arrow, ill-typed-equation, and key declaredness/source checks
  remain kernel-side

### Requirement: Keys declare injectivity over arrow tuples
The system SHALL accept an additive `schema.keys` list of declarations
`{"object": O, "arrows": [a, ...], "status": "accepted" | "proposed"}`
asserting that the arrow-value tuple is injective over `O`'s rows. Keys
SHALL be stored in canonical `(object, arrows, status)` order. Keys range
over arrows only: a column-level functional dependency uses the value-object
convention or the `rules --project` bridge, never an attribute
reinterpretation of this section.

#### Scenario: Keys round-trip and canonicalize
- **WHEN** a document declares several keys in an arbitrary input order
- **THEN** parsing succeeds, the schema carries them in canonical
  `(object, arrows, status)` order, and canonical serialization is
  byte-identical to the same keys declared in another input order; a
  repeated declaration is presentation and is kept

#### Scenario: Malformed key is rejected at its node
- **WHEN** a key names an undeclared object, names an undeclared arrow, names
  an arrow not sourced at its object, carries an empty `arrows` list, or
  repeats an arrow name
- **THEN** parsing fails with `invalid_key` carrying the line/column of the
  offending node (`/schema/keys/<i>`), and no key is silently repaired or
  dropped

#### Scenario: Proposed key is preserved as a question
- **WHEN** a key declares `status: "proposed"`
- **THEN** the parsed schema carries it like any other key, and the schema's
  accepted-key set is unchanged

### Requirement: Instance maps declare claimed row mappings
The system SHALL accept an additive `instance_map` section of
declarations `{"maps": [{"object": O, "rows": {"src": "tgt"}}]}` — a
claimed, total row mapping from the document's instance to another
instance of the same schema. The map SHALL be total over every object
of the schema (an uncovered row is a labeled parse error at that row's
node) and SHALL be stored in canonical `(object, rows)` order. The
section is omitted from canonical bytes when empty, so documents
without it keep their hash.

#### Scenario: Map round-trips and canonicalizes
- **WHEN** a document declares an `instance_map` in an arbitrary input
  order
- **THEN** parsing succeeds, the map is stored in canonical order, and
  canonical serialization is byte-identical to the same map declared in
  another input order

#### Scenario: Incomplete map is rejected at its node
- **WHEN** a map omits a row of any schema object
- **THEN** parsing fails with `incomplete_instance_map` carrying the
  line/column of the offending map node — never an implicit identity on
  the uncovered rows

#### Scenario: Absent map is hash-neutral
- **WHEN** a document without an `instance_map` section is parsed under
  the new minor
- **THEN** canonical bytes, hash, and every sealed ledger `model_hashes`
  entry are unchanged

### Requirement: Coproducts declare closed variants over injection arrows
The system SHALL accept an additive `schema.coproducts` list of
declarations `{"object": C, "arrows": [i1, ...], "status": "accepted" |
"proposed"}` where each arrow is a declared injection `V_k → C`. The
declaration asserts coverage and disjointness of `C`'s rows over the
injection images. Coproducts SHALL be stored in canonical `(object,
arrows, status)` order. The section is omitted from canonical bytes
when empty, so documents without it keep their hash.

#### Scenario: Coproducts round-trip and canonicalize
- **WHEN** a document declares several coproducts in an arbitrary input
  order
- **THEN** parsing succeeds, the schema carries them in canonical order,
  and canonical serialization is byte-identical to the same declarations
  in another input order; a repeated declaration is presentation and is
  kept

#### Scenario: Absent coproducts are hash-neutral
- **WHEN** a document without a `coproducts` section is parsed under the
  new minor
- **THEN** canonical bytes, hash, and every sealed ledger `model_hashes`
  entry are unchanged

### Requirement: Malformed coproducts are rejected at their nodes
The system SHALL reject a coproduct declaration that names an undeclared
object, names an undeclared arrow, names an arrow that is not an
injection `V_k → C` — its target is not the coproduct object, or it is
sourced at the coproduct object itself — carries an empty `arrows` list,
or repeats an arrow name, with one new stable code `invalid_coproduct` at
the offending node, mirroring the `invalid_key` discipline.

#### Scenario: Malformed coproduct is rejected at its node
- **WHEN** a coproduct names an undeclared object or arrow, names an
  arrow that is not an injection `V_k → C` (wrong target, or sourced at
  the coproduct object), carries an empty `arrows` list, or repeats an
  arrow name
- **THEN** parsing fails with `invalid_coproduct` carrying the
  line/column of the offending node, and nothing is silently repaired or
  dropped

### Requirement: Pullbacks declare pullback squares over leg and cospan arrows
The system SHALL accept an additive `schema.pullbacks` list of
declarations `{"apex": P, "legs": [p1, p2], "cospan": [f, g],
"status": "accepted" | "proposed"}` asserting the pullback universal
property over the instance (commutes, covers, unique). Declarations are
stored in canonical `(apex, legs, cospan, status)` order and omitted
from canonical bytes when empty, keeping every document without the
section hash-identical.

#### Scenario: Pullbacks round-trip and canonicalize
- **WHEN** a document declares several pullbacks in an arbitrary input
  order
- **THEN** parsing succeeds, the schema carries them in canonical
  order, and canonical serialization is byte-identical to the same
  declarations in another input order; a repeated declaration is
  presentation and is kept

#### Scenario: Absent pullbacks are hash-neutral
- **WHEN** a document without a `pullbacks` section is parsed under
  the new minor
- **THEN** canonical bytes, hash, and every sealed ledger
  `model_hashes` entry are unchanged

#### Scenario: Status defaults to accepted; proposed pullbacks are questions
- **WHEN** a declaration omits `status`, or a `proposed` pullback
  fails on the instance
- **THEN** the omitted status is accepted, and the proposed failure is
  a hypothesis-labeled question — never a constraint on satisfiability

#### Scenario: The cones field stays rejected
- **WHEN** a document declares a `cones` field
- **THEN** parsing still fails with `unknown_field` at the field node
  — the pullback capability is declarable only through
  `schema.pullbacks`, and no cone namespace is introduced

### Requirement: Malformed pullbacks are rejected at their nodes
The system SHALL reject a pullback declaration that names an undeclared
object, names an undeclared arrow, names a leg not sourced at the
declared apex, names a leg whose target is not the paired cospan
arrow's source, names cospan arrows whose targets differ, carries fewer
or more than two legs or two cospan arrows, or repeats an arrow name,
with one new stable code `invalid_pullback` at the offending node,
mirroring the `invalid_coproduct` discipline.

#### Scenario: Malformed pullback is rejected at its node
- **WHEN** a pullback names an undeclared object or arrow, names a leg
  not sourced at the apex, names a leg whose target is not the paired
  cospan arrow's source, names cospan arrows with different targets,
  carries a leg or cospan list whose length is not exactly two, or
  repeats an arrow name
- **THEN** parsing fails with `invalid_pullback` carrying the
  line/column of the offending node, and nothing is silently repaired
  or dropped

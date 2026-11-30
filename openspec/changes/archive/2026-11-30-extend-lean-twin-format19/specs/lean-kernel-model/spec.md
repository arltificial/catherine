# lean-kernel-model delta

## MODIFIED Requirements

### Requirement: Checker soundness is proven
The Lean model SHALL prove that every finding its `check` emits carries
a semantic witness: a violated equation on an applicable row (the
domain taken from the first non-empty side — the empty side is the
explicit identity, format 1.7), an unresolved cell accounted by a
dangling report, a duplicate resolved key tuple, a coproduct
coverage/disjointness failure, a pullback square's commutes, covers, or
unique failure, or a declared order's extensiveness, monotonicity, or
Galois-connection implication failure (formats 1.8–1.9) — witness
extraction is total over emitted findings.

#### Scenario: No witnessless finding is representable
- **WHEN** the soundness theorem is applied to any finding of the Lean
  `check` result
- **THEN** a semantic violation matching the finding's witness is
  extracted, and the theorem compiles `sorry`-free

#### Scenario: The equation domain follows the identity rule
- **WHEN** a document declares an endomorphic equation with an empty
  side (the explicit identity) and the instance violates it on a row
- **THEN** the completeness theorem yields the matching finding exactly
  as it does for a two-sided equation

## ADDED Requirements

### Requirement: The twin mirrors the declared-order families
The Lean model SHALL mirror `schema.orders` (object, closure,
predicate family, status, optional `connection: {peer, f, g}`) through
the mirror projection with the kernel's canonical order, and SHALL
leave a document that declares no order unchanged (no findings, inert
projection).

#### Scenario: The mirror projects orders in canonical order
- **WHEN** a document declares `schema.orders` entries in input-file
  order, with an optional connection on one entry
- **THEN** the mirror projection, mirror JSON, and decode carry the
  orders sorted by `(object, closure, predicates, connection, status)`,
  and a document without the section projects exactly as before

### Requirement: The twin executes the order verdicts
The Lean model SHALL execute extensiveness and monotonicity verdicts
and both Galois-connection implications over the declared predicate
families, with the Rust witnesses' exact field sets and canonical
sort order; unresolved cells leave their verdict undecided. Orders and
connection completeness theorems are out of scope of the twin's proof
contract (fixture-pinned like keys/coproducts).

#### Scenario: Parity holds over the order corpus
- **WHEN** the `lean-parity` oracle runs over fixtures declaring
  orders and connections (clean, extensive, monotone, forward,
  converse, lawful)
- **THEN** the normalized finding multisets agree exactly and the
  oracle exits green, `--check-build` included

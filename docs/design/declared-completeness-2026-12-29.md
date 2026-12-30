# The declared-completeness surface (beads `catherine-02d`)

Purpose: pin the instance-level closed-world declaration — `instance.completeness` — as format minor 10, its one agreement consequence (`absences` beside `agree`), and the boundary the Oedipus probe already established. This is the surface the sibling design
[`claim-status-quad`](claim-status-quad-2026-12-29.md) defers refuted to ("refuted becomes constructible only through a completeness surface") and [Gearon's stable/retractable flags](https://claude.ai/chat/8831b100-cd13-3a68-bd91-cab31f3ae6e4) require to be safe (retractable = relies on absence; absence is usable evidence only over a declared-complete list).

Date: 2026-12-29. Scope: parser + model + canonical + the agreement
surface. License: DESIGN §0 E5 (epistemic layers, honest labels); negative control: the same probe **rejected** the holds-by-cases status (catherine 0.7.1 vs SQL, 7 cases, SQL ties — the split stays consumer-side), so this change lands the declaration, never the status.

## Problem

The agreement check's contract is explicit: one-sided rows and keys are
silence — "agreement over the shared sub-schema, never a completeness
claim" (`crates/catherine-analysis/src/agree.rs`, `matched_rows`). That
is the right default, because absence proves nothing without a
closed-world declaration. Two consumers now need the declaration:

1. **The serving quad** (bogart side): `refuted` requires "nothing we
   could still load would make the statement true", which requires a
   declared-complete source. The kernel-side analog is a declared-complete
   row set: over it, a named row the counterpart declares and the complete
   side lacks is a fact, not silence.
2. **Derivation basis** (Gearon t2): a finding is *retractable* when it
   relies on something being absent; it is only safe when the list is
   declared complete. Kernel-side, the absence findings this change emits
   carry the declaration they rely on in their witness — the basis marker
   is the witness itself.

## The declaration

`instance.completeness` — an optional list of object names whose declared
row sets are **the complete set** (closed world on that object, relative
to what the counterpart names). Format minor **10** (`KNOWN_MINOR` bump):
a field the accepted version does not define is `unknown_field`, never
dropped, so the version gate is the red observable — a 1.10 document
fails `unsupported_version` at HEAD, and a 1.9 document carrying the
field fails `unknown_field`.

Validation (mirrors `check_rows`): every named object must be a declared
schema object (`syntax_key`, "instance completeness names undeclared
object"); duplicates are `duplicate_ident`; the set stores sorted
(`BTreeSet<Ident>`). Absent or empty is `None` on `Model` and omitted
from canonical bytes — every pre-1.10 document keeps its hash, exactly
the `instance_map` precedent.

## The consequence: absence over a declared-complete set

New analysis function `agree::absences(a, b, names_a, names_b) ->
Vec<Absence>`, beside (never replacing) `agree`:

- For each object `X` side A declares complete: every row name B
  declares for `X` that A's row set lacks is one
  `Absence { entity: X, key, declaring_side: A }`.
- Symmetric for B's declarations. Both sides declaring complete yields
  both directions; two witnesses for one missing row (each side missing
  it) cannot arise — the key names a row that exists on the
  non-declaring side.
- **An object the other side does not participate in at all stays
  silence**: nothing names the missing rows there, so nothing is
  observable. The declaration conflicts only with what the counterpart
  *declares*.
- The `agree` sweep itself is unchanged: cell mismatches keep their
  semantics; without declarations the runner's output is byte-identical.

The runner renders a separate `absences` section (human lines + the
`--json` envelope's `data.absences`, skipped when empty) and exits
through the violation class (3) when any absence exists — a declared
set contradicted by the counterpart is a witnessed conflict, not a
clean pass.

## What stays out

- **The `Refuted` arm**: not this change. The quad's type-level
  invariant (`ClaimStatus` has no refuted variant) stands until the
  quad lands; the claim-layer constructor that consumes a declared-complete
  set is the follow-up that composes with `add-claim-status-quad`
  (shared vocabulary, not code).
- **The vacuity wording**: `add-claim-status-quad` owns the check-surface
  vacuity warning; differentiating declared-complete zero rows from
  undeclared zero rows is that warning's extension, not this change's.
- **Holds-by-cases**: rejected by the probe's own verdict — one SQL
  query covers both Bogart patterns; the "allowed split" declaration
  stays consumer-side.
- No new finding kind, no persistence, no server (program boundary);
  the coverage arm of the census's obstruction report is bogart-side
  and refused here.

## API shape

```text
Model.completeness: Option<Completeness>       // engine model; None = pre-1.10
Completeness { objects: BTreeSet<Ident> }
agree::absences(a, b, names_a, names_b) -> Vec<Absence>
Absence { entity: Ident, key: String, declaring_side: Side }   // Side::{A,B}
```

## Edge cases

- `completeness: []` — parses (minor 10), stores `None` (hash-neutral),
  emits nothing.
- An object declared complete on both sides with identical row sets —
  zero absences; the declaration is jointly consistent.
- A declared-complete object with zero declared rows and a counterpart
  that names rows of it — one absence per counterpart-named row (the
  declaration says the set is empty; the counterpart disagrees).
- `absences` output is sorted by `(entity, key, side)` — deterministic,
  mirrors `agree`'s sort discipline.

## Public-surface discipline

One model field, one analysis function, one runner section, one
`KNOWN_MINOR` bump. No `EpistemicLabel` change, no findings-taxonomy
change, no serde on the analysis layer (the CLI owns the DTO, as it
owns every envelope). Old fixtures keep their canonical bytes; the
golden harness proves the neutrality.

# Change: Add the declared-completeness surface — closed-world row sets with witnessed absence

> Beads: `catherine-02d` · design note:
> `docs/design/declared-completeness-2026-12-29.md` · source: Claude session
> 8831b100 t2–t3 (Oedipus probe; retrieval `catitas show 8831b100`) ·
> sibling spec: `add-claim-status-quad` (consumes this surface for
> `refuted`; shares the vocabulary, not code)

## Why

The agreement check's contract is "one-sided rows are silence — never a
completeness claim", and that is correct without a closed-world
declaration: absence proves nothing unless a set is declared complete.
The Oedipus probe (catherine 0.7.1 vs SQL, 7 cases) showed the
serving-side `refuted` status and Gearon's retractable findings are
constructible only once a list is declared complete, and the probe's own
verdict rejected the holds-by-cases *status* while keeping the two
declarations as the durable kernel idea. The quad design defers refuted
to exactly this surface. Today the kernel cannot even state "this row
set is the complete set": a 1.9 document carrying the field is
`unknown_field`, a 1.10 document `unsupported_version`.

## What

- Format minor 10: optional `instance.completeness` — object names whose
  declared row sets are the complete set. Validation mirrors
  `check_rows` (undeclared object → `syntax_key`; duplicates →
  `duplicate_ident`; stored sorted). Absent or empty is `None` on
  `Model`, omitted from canonical bytes — pre-1.10 documents keep their
  hash (the `instance_map` precedent).
- `agree::absences` beside `agree`: a row the *counterpart* names that a
  declaring side's complete set lacks is one witnessed `Absence`; an
  object the other side does not participate in stays silence; without
  declarations the runner's output is byte-identical.
- The `agree` runner renders a separate `absences` section (`data.absences`,
  skipped when empty) and exits through the violation class (3) when any
  absence exists.

## Impact

- Affected specs: `declared-completeness` (new capability, delta below).
- Affected code: `crates/catherine-engine/src/model/mod.rs`
  (`Completeness`, `Model.completeness`), `crates/catherine-core/src/parse/`
  (`KNOWN_MINOR` → 10, `RawInstance.completeness`, validation, build
  wiring), `crates/catherine-core/src/canonical/instance.rs`
  (hash-neutral emission), `crates/catherine-analysis/src/agree.rs`
  (`Absence`, `absences`), `crates/catherine-cli/src/runners/agree.rs`
  (section + exit), tests + two 1.10 fixtures.
- Non-goals: no `Refuted` arm (type-level invariant stands until the
  quad lands; the claim-layer constructor is the follow-up), no vacuity
  warning wording (the quad's task), no holds-by-cases status (rejected
  by the probe), no new finding kind, no persistence.

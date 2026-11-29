# Design: add-sigma-pi-migration

## Decisions

**Decision 1 — direction is an option on `migrate`, not a new verb.**
Three verbs would invite three divergent implementations and three
finding taxonomies. `--direction delta|sigma|pi` keeps one execution
path, as `check`/`findings` already do. Default `delta` preserves every
existing invocation byte-for-byte.

**Decision 2 — each direction has its own loudness, in the same
channel.** Δ reports `lost data` (exit 8). Σ inverts the failure: it
*creates* rows, so it reports `invented row` / `invented cell` with the
same `executed` label and the same exit class. Π reports `unwitnessed
row` — a source row the target side never accounts for. The labels are
new; the class table, envelope shape, and witness structure are not.

**Decision 3 — the composition law compares *instances*, not schemas.**
`migrate` is reindexing; the law is `Π_? ∘ Δ_?` style coherence on
data. Concretely: for maps `f: A→B` and `g: B→C`, migrating an instance
via `f` then `g` MUST equal migrating via `g∘f`. The engine computes
both and diffs the resulting row/cell sets. First divergence wins, with
the row and both values — the same witness discipline as `agree`.

**Decision 4 — Π needs no new declaration.** A universal claim is
expressed by the *absence* of unwitnessed rows over a declared map.
Nothing is added to the document format beyond `--direction pi`; a
model that says nothing about Π keeps its exact bytes and its hash.

**Decision 5 — format version does not move.** All three directions
read the existing `schema_map`. A document gains no new field, so
`KNOWN_MINOR` stays where it is and absent-usage documents remain
hash-neutral.

## Risks

- Σ's invented rows can be surprising at fleet scale (union of 18
  instances). Mitigation: the summary line always prints the invented
  count, and the findings are one per row, never aggregated away.
- Composition checking doubles the work of a migration run. Mitigation:
  opt-in third hop, bounded by the existing budget mechanism, with
  `unknown` when the budget expires.

## Alternatives rejected

- **A separate `federate` command.** Federating is Σ over a union of
  instances; a second verb would duplicate map handling and the
  finding taxonomy.
- **Computing Π as a post-filter over Δ.** Π is the right adjoint, not
  a filter: it must report source rows with *no* target witness, which
  post-filtering Δ cannot see because Δ has already dropped them.

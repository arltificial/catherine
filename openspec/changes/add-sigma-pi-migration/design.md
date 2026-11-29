# Design: add-sigma-pi-migration

## Decisions

**Decision 1 — direction is an option on `migrate`, not a new verb.**
Three verbs would invite three divergent implementations and three
finding taxonomies. `--direction delta|sigma|pi` keeps one execution
path, as `check`/`findings` already do. Default `delta` preserves every
existing invocation byte-for-byte.

**Decision 2 — each direction has its own failure mode, named after
what it actually does.** Δ reports `lost data` (exit 8): rows and cells
that had no image. Σ is a union, so its failures are on the target side:
`undelivered target row` (the fiber was empty, so the sum left the target
row with nothing) and `duplicated source row` (one source row reached
several target rows). Π is a product, so its failure is an invention:
`invented default row` (an empty fiber yields the terminal element, so
the target carries a row no source row produced). The labels are new;
the class table, envelope shape, witness structure and the `executed`
epistemic label are not.

**Decision 3 — the composition law compares *instances*, not schemas.**
`migrate` is reindexing; the law is `Π_? ∘ Δ_?` style coherence on
data. Concretely: for maps `f: A→B` and `g: B→C`, migrating an instance
via `f` then `g` MUST equal migrating via `g∘f`. The engine computes
both and diffs the resulting row/cell sets. First divergence wins, with
the row and both values — the same witness discipline as `agree`.

**Decision 4 — neither direction needs a new declaration.** Both read
the existing `schema_map`; nothing is added to the document format
beyond `--direction`, so a model that uses neither keeps its exact bytes
and its hash. Note the deliberate omission: totality claims ("every X
has a Y") are *not* expressed here. They are a surjectivity condition on
a declared map and are already statable with `keys` plus dangling
findings; borrowing Π for them would misdescribe the product and give a
right answer for the wrong reason.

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
  `unknown` when the budget expires. It is a separate ticket
  (`catherine-aci`) for exactly this reason.
- Σ's duplication findings can be numerous on a wide schema map.
  Mitigation: one finding per duplicated *source* row (naming all its
  targets), not one per resulting target row.

## Alternatives rejected

- **A separate `federate` command.** Federating is Σ over a union of
  instances; a second verb would duplicate map handling and the
  finding taxonomy.
- **Computing Π as a post-filter over Δ.** Π is the right adjoint, not
  a filter: it must report source rows with *no* target witness, which
  post-filtering Δ cannot see because Δ has already dropped them.

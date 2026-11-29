# Change: Σ and Π migration — the two pushforwards `migrate` never had

> Beads: `catherine-7c5` (direction plumbing + Σ), `catherine-y95` (Π),
> `catherine-aci` (composition law)
>
> Grounding: `charly/eco-views` (21-document fleet model). The corpus
> uses `migrate` for Δ (reindex) and is loud about lost rows; the two
> sibling migrations answer questions the fleet asks constantly and are
> answered today by shell loops and hand-written coverage declarations.

## Why

`schema_map` + `migrate` implement one of the three functorial data
migrations: **Δ**, pulling data back along a schema map, with lost rows
and lost cells enumerated as findings. The other two directions have
different failure modes, and both are real in the fleet:

- **Σ is a union ("sum up" data).** It turns a source instance into a
  target instance by summing what lands in each target row, so it
  *multiplies*: one source row with several target images yields several
  target rows. Its two loud failures are therefore on the target side —
  a target row that no source row delivers is left empty, and a source
  row that fans out appears more than once. That is the federated view:
  "which repos have a config older than their pin", "every ticket in the
  fleet touching `ah`", "where did this setting get copied to".
- **Π is a product ("pair and query" data).** It turns a source instance
  into a target instance by taking the product over each target row's
  fiber — and a product over an *empty* fiber is the terminal element,
  so Π **invents a default row** where nothing supplied one. That is the
  dangerous silent case: a value appears in the target that no source
  row produced.

There is also no law tying migrations together: a two-hop reindex
(A→B→C) and the one-hop reindex (A→C) are never compared, so a
migration pipeline drifts silently — the exact failure Δ was built to
make loud, one level up.

## What Changes

- **Σ (left pushforward) becomes executable.** `migrate --direction
  sigma` sums the source instance into the target. Two findings:
  `undelivered target row` (a target row no source row reaches — the
  union produced nothing for it) and `duplicated source row` (a source
  row that reaches several target rows, named with its targets).
- **Π (right pushforward) becomes executable.** `migrate --direction
  pi` takes the product over each target row's fiber. One finding:
  `invented default row` — a target row whose fiber was empty, so the
  result carries the terminal element where no source row exists. The
  witness names the target row and confirms the empty fiber.
- **Migration composition becomes a law.** Two-hop versus one-hop
  reindexing over the same instance MUST agree; a disagreement is a
  `violation` naming the first differing row and both values. This is
  what makes a multi-hop pipeline safe, and it is tracked separately
  (`catherine-<compose>`) because it is a distinct cycle.
- **`migrate` grows a direction, not a sibling command.** The existing
  invocation keeps its bytes and exit codes; `--direction` defaults to
  `delta`.

## What this does NOT do

- **Totality claims are not a migration.** "Every ticket has a test" is
  a surjectivity condition on a declared map, not a product. It is
  already expressible with `keys` and dangling findings; this change
  does not add a totality surface and does not pretend Π is one.
- No new schema-map grammar: all three directions consume the same
  `schema_map`, and the format version does not move.

## Kill criteria

If, after landing, Σ and Π are used only in the corpus fixtures and
never on a real repo (measurable as: no `--direction` invocation outside
tests for two release cycles), the two directions are reverted to a
documented non-goal rather than maintained. Δ was justified by a real
bug class; Σ and Π must earn the same.

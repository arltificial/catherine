# Change: Σ and Π migration — the two adjoints `migrate` never had

> Beads: `catherine-7c5`
>
> Grounding: `charly/eco-views` (19-document fleet model). The corpus
> uses `migrate` for Δ (reindex) and is loud about lost rows; the two
> sibling migrations that answer the questions the fleet actually asks
> are absent, so they are answered by shell loops and by hand-written
> coverage declarations instead.

## Why

`schema_map` + `migrate` implement one of the three functorial data
migrations: **Δ**, pulling data back along a schema map, with lost rows
and lost cells enumerated as findings. Two questions the ecosystem asks
routinely have no executable form:

- **The federated view (Σ).** "Which repos have a config older than
  their pin?", "every ticket across the fleet that touches `ah`" — a
  union over the fleet's per-repo instances. Today these are shell
  loops over `bd`/`git`, outside any checked surface.
- **The universal claim (Π).** "every ticket has a test", "every
  scenario has a contract", "every export is tracked". Today these are
  approximated by coproduct coverage and dangling findings, which can
  only report what *is* there, never that a mapping is *total*.

There is also no law tying migrations together: a two-hop reindex
(A→B→C) and the one-hop reindex (A→C) are never compared, so a
migration pipeline can drift silently — the exact failure the Δ surface
was built to make loud, moved one level up.

## What Changes

- **Σ (left pushforward) becomes executable.** `migrate --direction
  sigma` reindexes forward, *inventing* target rows where the schema
  map lands several source rows on one target row. Every invented row
  is a finding: invention is loud, the way loss already is.
- **Π (right pushforward) becomes executable.** `migrate --direction
  pi` lifts a target-side claim to the source side and reports every
  source row that no target row witnesses. This makes totality claims
  ("every X has a Y") statable without inventing a new declaration
  kind.
- **Migration composition becomes a law.** Two-hop versus one-hop
  reindexing over the same instance MUST agree; a disagreement is a
  `violation` naming the first differing row and both values. The
  three directions are declared to compose (Δ ⊣ Σ ⊣ Π), and the
  coherence check is what makes a multi-hop pipeline safe.
- **`migrate` grows a direction, not a sibling command.** The existing
  `migrate` invocation keeps its bytes and exit codes; `--direction`
  defaults to `delta`.

## Out of scope

- New schema-map grammars: Σ and Π consume the same `schema_map`.
- Instance-level (rather than schema-level) morphisms — that is
  `naturality`.
- Any change to `check` or the finding taxonomy: the three directions
  reuse the existing labels.

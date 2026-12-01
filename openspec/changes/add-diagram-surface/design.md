# Design — add-diagram-surface

## Context

The maintainer ruled the narrow carve-out in (ticket `catherine-1mi`
notes, 2026-12-01) after the specodelic leverage check. specodelic's
`src/graph.rs` is the proven pattern: projection rows derived once,
deterministically; pure template renderers over those rows; byte-stable
output; rendering external; absences annotated, never silently clean.
Catherine's `query` reachability (ported from specodelic's
`acset/query.rs`) already provides the reachability machinery the islands
require.

## Goals

- One read-only command, zero new semantics, four views of one projection.
- The non-goal keeps its teeth: the carve-out is worded to refuse
  diagrammatic *reasoning* explicitly.

## Non-Goals

- SVG emission, graphviz invocation, layout options, interactive viewers.
- String-diagram fusion or any path calculus over equations.
- Editing surfaces — the command never writes documents.

## Decisions

### Decision 1: Transplant the pattern, not a dependency
specodelic is an application with corpus-specific types (`Spec`, `Link`);
catherine depends on nothing of it. We copy the architecture — derive
projection rows once, render with pure functions over those rows — and the
conventions (D3/D8 below), not a crate. Precedent: the `query` primitive
transplant (DESIGN.md sibling-implementations E-table, specodelic
`query.rs` row).

*Alternative considered and rejected (2026-12-01, with the maintainer):
extracting the generic ~250 LOC (escapes, sorted-line emission, TSV rows,
labeled empty markers — after parameterizing specodelic's D8 style table)
into a shared crate housed in gently. Rejected because: gently is
GPL-2.0-or-later while both consumers (specodelic, catherine-core) are
Apache-2.0 — a workspace-licensed crate is undependable for them, and a
license override is a permanent convention deviation; gently's own DOT
writer is oracle-pinned (Graph::Easy v0.69 differential gate, c4 round
trip) and emits a different dialect (no `node[…]`/`edge[…]` default
blocks, `GRAPH_0` skeleton) — the wrong frozen contract for view
templates; and gently's parse→model→layout→render pipeline never consumes
the kit, so it would have no internal owner. Two golden-frozen consumers
also mean a crate that ships once and never changes — transplant dominates
until a third Rust consumer appears; the growth path is a standalone
Apache-2.0 crate with the visual grammar as a caller-supplied parameter.*

### Decision 2: Rendering stays 100 % external (specodelic D8)
The ticket originally proposed "SVG via graphviz when on PATH, Mermaid as
fallback". The ecosystem rule is the opposite: the tool never shells to a
renderer. Amended: `dot` is the rendering source of truth (users run
graphviz themselves), `mermaid` is a first-class text view, `edges` is the
parseable row view. This also deletes the PATH-detection and
fallback-chaining logic the ticket would have needed.

### Decision 3: A view is never cleaner than the artifact (specodelic D3)
Missing wires, islands, and empty-armed objects render as labeled
annotation rows (edges/JSON) and red-dashed note nodes (dot/mermaid). An
empty view emits a labeled marker row (`no_wiring`-style), never a
silently clean output. (Dangling declarations are *not* an annotation
case: catherine refuses a declared arrow naming a nonexistent row at
parse time — USING.md's `dangling` finding is about absent *values*, and
a missing row is rejected before any projection exists. The specodelic
vocabulary does not transfer on this point.)

### Decision 4: Islands reuse reachability — no new analysis
Weakly-connected components fall out of the existing `query` closure:
reach an undirected edge set by running the closure over each arrow
together with its reverse, over populated rows. Objects with 0 rows are
clustered by schema adjacency (they have no rows to reach through), and an
object with rows whose closure reaches nothing else is its own island.
The component computation lives in `catherine-analysis` beside `query.rs`
so both share the traversal vocabulary.

### Decision 5: Exit and output-selection contract — a render is never a finding
`diagram` parses and builds but never executes checks: exit 0 on any
completed render, the shared labeled error (exit 1) on parse/build
refusal, exit 2 for usage errors. Output selection is pinned (this is the
first catherine command pairing `--format` with the envelope):

- `--format dot|mermaid|edges` selects the text view; **default `dot`**
  (the rendering source of truth, Decision 2).
- `--json` emits the standard envelope carrying the *projection* (rails,
  wires, row counts, islands, absence annotations) — never a rendered
  text view.
- `--format` combined with `--json` is a labeled usage error (exit 2) —
  never a silently ignored flag.
- With neither flag: **human by default** — the cli spec pins
  human-by-default regardless of TTY (`config.rs` "explicit flag >
  config > human default"; an auto-flip under a CI pipe would break the
  human transcript). `catherine.toml` `format = "json"` flips the
  default to the envelope; an explicit flag always wins.

### Decision 6: Docs carve-out wording, one clause in two files
PROPOSAL §3 (docs/PROPOSAL.md:100) and USING.md:300 gain the same clause:
rendering from computed structure is presentation; diagrammatic reasoning
(path calculus, string-diagram rewriting) remains refused. The refusal
list itself is untouched — the clause is a reading, not a retraction.

### Decision 7: Byte-stability by construction, with per-view ordering
Ordering is pinned per view (the sorted and the declared are different
contracts): the `dot` and `mermaid` views emit lines through a `BTreeSet`
(specodelic's `render_dot` shape — lexicographic order, sorted dedup, a
duplicated declaration renders one line); the `edges` view emits
parseable rows in derived order (rails in declared order, wires in
declared order, annotation rows after, the labeled marker row when
empty); the JSON payload's arrays follow the projection's order. Golden
tests over `fixtures/` pin the byte output.

## Risks / Trade-offs

- Renderers accrete: mitigated by Decision 2 (no SVG/graphviz in-tree) and
  golden files pinning churn.
- Precedent on release criteria: mitigated by Decision 6's wording — the
  clause names what was carved out and re-refuses the rest explicitly.
- Islands walk every populated row through the closure — bounded by the
  existing `query` machinery; no new traversal complexity, but large
  instances pay the closure cost on every render.
- [alternatives considered: keep downstream (rejected: the maintainer
  ruled the demand in-scope; the ruling is recorded in the ticket); a
  `--diagram` flag on `check` (rejected: it would entangle the findings
  exit contract with presentation)]

## Migration Plan

New command, no existing surface changes. Two spec deltas in this change:
the new `diagram` capability, and an ADDED `cli` requirement for the
command's surface contract (the add-check-cli precedent — every command
addition carries its cli delta); the `cli` Purpose's command enumeration
syncs at archive. No MODIFIED deltas are shared with other capabilities.

## Open Questions

- Whether `edges` TSV should carry per-row instance counts on wire rows
  (the wiring-projection aggregation) or only the raw rows — decided at
  implementation by golden-diffing against the vandelay prototype's
  readable output. (Row *order* is already pinned by Decision 7.)

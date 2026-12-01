# Change: Diagram surface — rendering computed structure, read-only

> Beads: `catherine-1mi` (maintainer ruling recorded in the ticket notes,
> 2026-12-01: rule in — narrow, via the specodelic precedent)

> Grounding: specodelic already ships this surface for its corpus —
> `src/graph.rs` (2273 LOC): pure template projections over derived rows
> (`spk graph --format edges|dot|mermaid`), zero graph crates, byte-stable
> `BTreeSet`-sorted output, rendering kept 100 % external (D8: the tool
> never shells to a renderer), and the D3 rule *a view is never cleaner
> than the artifact* — typing violations and dangling references render as
> red-dashed annotation nodes, never silently clean. Its `--view wiring`
> projection (specodelic-5qj) collapses edges to aggregated pairs with
> instance counts and a labeled `no_wiring` empty row. Catherine already
> transplanted one specodelic primitive this way (the `query` reachability,
> docs/DESIGN.md sibling-implementations E-table, specodelic `query.rs`
> row). Demand is demonstrated downstream: a 177-LOC consumer script
> (`vandelay extractors/catherine/render_wiring.py`) renders the 33-arrow
> commercial-edge slice and shows its DemandSignal's missing counterparty
> wire as the structural gap it is.

## Why

PROPOSAL §3 refuses *wiring diagrams* as a release criterion. The refusal
targets diagrammatic **reasoning** — the list it sits in is theorem
proving, rewriting engines, multi-logic translation. A read-only rendering
of structure the kernel already computes is presentation, not calculus,
and it serves the tool's stated value (USING.md: the value is thinking
pressure — the questions a back-of-the-napkin diagram hides): the
honest-absence render makes undeclared wires *visible as gaps*. The
maintainer ruled the narrow carve-out in on 2026-12-01 after the specodelic
leverage check; this change records the ruling and lands the surface.

## What Changes

- **New read-only `catherine diagram` command.** Parses and builds the
  document, never executes checks, never emits a finding. A render is a
  successful tool run (exit 0); a parse refusal stays the labeled error it
  already is. The command surface (format selection, envelope, exit
  codes) is an ADDED `cli` requirement — the add-check-cli precedent.
- **Objects as rails, arrows as wires, instance row counts per object.**
  Every declared object and arrow renders even when empty — an object with
  0 rows and an armed equation (at least one accepted equation names it as
  domain object) renders *distinctly* (honest absence).
- **Islands.** Weakly-connected components over the typed instance,
  computed with the existing `query` reachability machinery — no new
  analysis. Structurally disconnected regions (e.g. a demand signal that
  cannot reach any entity) render as separate clusters with the missing
  wire drawn as an annotated absence — never silently clean.
- **Equations as a legend, never fused.** Equations render as identified
  paths (`lhs = rhs` compositions) in a legend beside the graph. No string-
  diagram fusion, no path calculus: diagrammatic reasoning stays refused.
- **Three text projections + the JSON envelope.** `dot` (the rendering
  source of truth), `mermaid` (first-class text view), `edges` (the
  parseable projection rows), `--json` per the CLI contract carrying the
  projection payload (rails, wires, row counts, islands, absence
  annotations). Rendering stays 100 % external: no graphviz shelling, no
  SVG in-tree (amends the ticket's original proposal, per the ecosystem
  D8 rule).
- **Docs carve-out.** PROPOSAL §3 and the USING.md non-goals line gain one
  clarifying clause: rendering from computed structure is presentation; no
  diagrammatic reasoning.

## Capabilities

### New Capabilities

- `diagram` — the read-only render surface: projection rows derived from a
  built document, islands over the typed instance, honest-absence
  annotations, and the dot/mermaid/edges/JSON projections.

### Modifications to Existing Capabilities

- `cli` — ADDED requirement: `catherine diagram` joins the command
  surface (format selection with default `dot`, envelope/projection
  relationship, exit contract). Behavior depth stays in the `diagram`
  capability; the Purpose's command enumeration syncs at archive.

## Impact

- Affected specs: `diagram` (new capability, this directory) + `cli`
  (ADDED command-surface requirement, this directory).
- Affected code (implementation, per tasks.md):
  `crates/catherine-analysis/src/` (projection rows + weakly-connected
  components beside `query.rs`), `crates/catherine-cli/src/render/` (the
  pure template renderers), `crates/catherine-cli/src/cli/commands.rs` +
  `dispatch.rs` (command wiring), golden tests over `fixtures/`.
- Docs: `docs/PROPOSAL.md` §3 line, `docs/USING.md` non-goals line, the
  command table entry.
- Beads: `catherine-1mi`. Out of scope: SVG/graphviz integration, layout
  options, interactive viewers, any equation execution or fusion.

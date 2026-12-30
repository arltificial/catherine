# Composition Families — Obstruction Report over the Composition Surfaces

Bead: `catherine-svn` · License: DESIGN §0 E6 + E5 · P6 satisfied. Follow-up
to `catherine-gfp` (family identity + report shape pinned there); reuses the
same grouping through one generic implementation.

## Surfaces

1. **`check a b` (--json + human)**: the sourced findings the joint walk
   already emits (`emit_findings`) cluster into families under
   `data.obstructions` — **skipped when empty** (additive `Vec` with
   `skip_serializing_if`, so every pre-existing envelope stays
   byte-identical). Human mode prints the same §5 family lines agree
   prints (`render_obstructions`, reused verbatim).
2. **`merge left right` (human)**: the UNKNOWN merge cells already
   rendered one-per-line gain a family summary — one line per entity the
   cells cluster on: `obstruction family <entity>: <n> unresolved merge
   cell(s)`. No JSON surface exists for merge; none is added.

## The anchor law (family identity over findings)

Each finding anchors at **the schema object its offending cell(s) live
on**, resolved through the glued schema — the same convention gfp pinned
(the shared object the conflicts cluster on). Arrows involved = the
witness's named arrows, or its violated declaration's arrows:

| Witness | Entity | Arrows involved |
|---|---|---|
| Equation(equation i) | lhs path's source object | lhs + rhs path arrows |
| Key(key i) | `keys[i].object` | `keys[i].arrows` |
| Naturality(arrow) | `arrows[arrow].src` | the arrow |
| MigrationNaturality(path) | `path[0]`'s source object | the Δ path arrows |
| Coproduct(coproduct i) | `coproducts[i].object` | `coproducts[i].arrows` |
| Pullback(pullback i) | `pullbacks[i].apex` | legs + cospan |
| Order(order i) | `orders[i].object` | closure + predicate arrows |
| Dangling(arrow) | `arrows[arrow].src` | the arrow |
| Redundant(derivable) | derivable path's source | derivable + reduces_to arrows |
| Contradiction(scope) | first resolvable declaration's object | every named declaration's arrows |
| ParallelPaths(lhs) | lhs path's source object | lhs + rhs arrows |

**Exclusions (documented, not silent)**: `Underconstraint(UncoveredInputs)`
names a class plus dense rows in no named object, and `Granularity`
sentences the schema's arrow shape, not a row — neither clusters on a
shared object, so neither enters a family; both still render fully in
`data.findings` and the human output. The families are one aggregate view
beside the findings, never a replacement for them.

Anchor resolution is total over every shape the kernel's check walk
emits (`engine_families` + `order_findings`: dangling, equations, keys,
coproducts, pullbacks, orders). Unreachable shapes (naturality over
instance maps, migration naturality) resolve by the same law when the
schema can resolve their path.

## Grouping

`catherine_analysis::obstructions::cluster` — the generic form of gfp's
grouping: entries `(entity, arrows, member)` fold into families keyed by
entity (sorted), arrows deduplicated + sorted, members in the caller's
natural order. agree's `obstructions` becomes a thin adapter (its member
sort preserved); the composition adapter passes findings in walk order;
merge passes cells keyed by the witness's entity string. One grouping
implementation, three adapters — no second convention.

## Laws carried over from gfp, unchanged

- The report never gates exit codes — the findings (and merge cells)
  already do. Zero families render nothing (human) or omit the field
  (JSON on check).
- Family members stay borrowed until serialization; the envelope DTO
  clones only the members it embeds.
- Ordering: families by entity name, arrows deduplicated + sorted.

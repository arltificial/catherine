# The consistency radius — declared per-field pseudometric (beads `catherine-s3t`)

Purpose: pin the radius's measurement law — what distance each compared
cell contributes, what scale normalizes it, and what the radius is NOT
— before implementation, per the bead's own remediation note (EXEC-004:
the scale choice is this ticket's one DESIGN step; the implementation
consumes the pinned table, never picks a scale).

Date: 2026-12-30. License: DESIGN §0 E5 + E4 boundary honesty. Grounding:
Hansen–Ghrist consistency radius (bounds the distance between an
assignment and the nearest global section — here: how far the two
instances are from agreeing cell-for-cell, graded rather than boolean);
meta census F4 ("N as software, P as definition to reuse"); meta
delta-operator 2 of the SUSTAINED build-in-SQL verdict.

## The measurement law

`radius::radius(a, b, names_a, names_b) -> RadiusReport` walks the same
comparison space as `agree` — shared arrows (same name, same src/tgt) ×
rows matched by presentation name — and assigns each compared cell a
distance:

| Cell state | Distance |
|---|---|
| both values defined, both spellings are keys of the arrow's declared value map | `\|num(a) − num(b)\| / s` |
| both values defined, otherwise (no scale declared, or either spelling unmapped) | `1` |
| exactly one value dangling (`None`) | `1` |
| both values dangling | not compared (silent agreement, as `agree`) |

- **Field radius** = sup over one shared arrow's compared cells.
- **Aggregate radius** = sup over all compared cells; `null` when zero
  cells were compared (no shared rows or no shared arrows) — never a
  silent `0`.
- **The radius never gates exit codes.** The disagreement witnesses are
  the signal; the radius is a measurement beside them.

## The pseudometric edge (why "pseudo")

A mismatched cell whose two spellings parse to the same number
(`"1.0"` vs `"1"` under a declared scale) contributes distance `0` —
distinct points, zero distance. That is exactly what makes this a
pseudometric, and it is honest: the radius measures *distance to
agreement*, the witness list *names the disagreement*. Consequence: the
bead's filed bi-conditional ("radius = 0 exactly when the sweep has zero
cell mismatches") holds on all-discrete documents and holds as `radius
= 0 ⇒ no distance-bearing mismatch`, but a numerically-equal spelling
mismatch can pair with radius `0`. The red tests pin the bi-conditional
on discrete fixtures; the edge is documented here, not engineered away.

## The scale declaration (format minor 11)

Instance-level additive field, the completeness precedent. **The kernel
declares numbers, it never parses them**: the ident charset
(`[A-Za-z_][A-Za-z0-9_]*`) forbids digit-led spellings, so value-side
`f64::from_str` could never fire — the scale therefore carries an
explicit value→number map, zero grammar, fully declared:

```json
"instance": { "rows": {…}, "tables": {…},
              "scales": { "signing_date": {
                  "divisor": 1000,
                  "values": { "d20261215": 20261215, "d20261216": 20261216 } } } }
```

- Keys are **arrow names**. Each entry carries the **positive integer
  divisor** (`u64`) and the **value map** (`BTreeMap<Ident, f64>`)
  assigning a number to each spelling that participates in the graded
  channel. The distance divides the absolute numeric difference by the
  divisor, so the divisor is "the difference that reads as one full
  unit of disagreement" — the declarer's judgment call, pinned in the
  document, never inferred.
- A spelling absent from the map (either side) falls back to the
  discrete `1` — the map is the author's assertion of what is numeric;
  the fallback is honest, not an error. An empty map is legal: the arrow
  then measures fully discrete.
- Validation mirrors `check_completeness`: every key must be a declared
  schema arrow (`syntax_key`, "instance scales name undeclared arrow");
  a divisor of `0` is rejected (`Syntax`, "instance scale must be a
  positive number") — a zero divisor divides by zero and asserts
  nothing about nearness. Absent or empty → `None` on `Model`, omitted
  from canonical bytes — every pre-1.11 document keeps its hash.
- **Scale resolution across sides**: each side's spelling resolves
  through its **own** declaration first, falling back to the other
  side's map — the near-match between two documents has each spelling
  mapped only where it is spelled; the **divisor** is side A's when
  declared, else side B's. Documented asymmetry — the first document is
  the measurement's reference side.
- **The pseudometric edge survives the revision**: two distinct
  spellings mapped to the same number (`"d01000"` → 1000, `"d1000"` →
  1000) contribute distance `0` while their witness fires — distinct
  points, zero distance.

## Report shape

- `RadiusReport { value: Option<f64>, max_field: Option<Ident>,
  breakdown: Vec<(Ident, f64)> }` — `value` the aggregate (null when
  undefined), `max_field` the argmax arrow, `breakdown` the per-arrow
  field radii **with distance > 0**, sorted by arrow name.
- CLI: `data.consistency_radius` (number or null, always present) +
  `data.radius_breakdown` (skipped when empty) + one §5 human line
  (`consistency radius: R (max field: X)`) when defined.

## What stays out

- No smoothing or merging of disagreements (neural-sheaf line refused —
  the census's category error).
- No edit-distance, no date grammar, no per-locale numeric formats: the
  only graded channel is the declared numeric scale; everything else is
  discrete.
- No exit-code coupling, no new finding kind, no persistence; the
  declared-complete surface (`catherine-02d`) is untouched.

## Edge cases

- A side's spelling unmapped under the declared scale → discrete `1`.
- Exactly one side declares a scale → the declaring side's rule applies
  (A wins on ties).
- Clean sweep over compared cells → radius `0.0`, `max_field` null,
  empty breakdown.
- One-sided rows (counterpart doesn't participate) → not compared; they
  contribute neither distance nor definedness.

## Public-surface discipline

One model field (`Model.scales: Option<Scales>`, own file under the
400-line gate), one analysis module (`radius.rs`), one runner payload
pair, one `KNOWN_MINOR` bump (10 → 11). No `EpistemicLabel` change, no
findings-taxonomy change, no serde on the analysis layer.

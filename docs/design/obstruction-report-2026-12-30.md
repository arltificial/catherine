# Obstruction Report — Failed-Gluing Families over the Agree Surface

Bead: `catherine-gfp` · License: DESIGN §0 E6 (findings distinguished) + E5 ·
P6 gate satisfied (`catherine-9vv` closed). Grounding: meta delta-operator 4 of
the SUSTAINED build-in-SQL verdict — "obstruction report
(configured/indexed/verified + conflicting overlaps)".

## Scope boundary (the program boundary)

The coverage arm of the delta operator — *configured / indexed / verified* —
is bogart-side and REFUSED for catherine: catherine emits verdicts only. The
kernel slice here is the **conflicting-overlaps aggregation** exclusively, at
presentation level, over witnesses catherine already emits
([`Disagreement`] from `agree.rs`). No new detection axis.

## What the report is

One report naming each **failed-gluing family**: the shared object the
conflicts cluster on, the family's member witnesses, the per-family count,
and the distinct arrows involved. Pure aggregation — a re-view of the
disagreement witnesses, never a second pass over the documents.

## The laws (pinned by tests)

- **Family identity**: the shared object name — `Disagreement.entity`, the
  arrow's source, the very object agree's rows are matched within. Conflicts
  cluster on the entity whose rows failed to glue.
- **Deterministic ordering**: families sorted by entity name; member
  witnesses sorted by their natural order (`entity, key, arrow, values`);
  the arrows list is deduplicated and sorted.
- **Empty law**: zero conflicts render an *empty* report — `data.obstructions`
  present as `[]` under `--json`, no §5 lines in human mode, exit 0. Present,
  not error.
- **No new gate**: obstructions never gate the exit code — the disagreement
  witnesses already do; the report is a presentation over them.

## Surface

- `catherine-analysis` (serde-free): `obstructions::obstructions(&[Disagreement])
  -> Vec<Obstruction>` — borrowed members, zero clones.
- CLI `agree` runner (CLI owns every envelope): `data.obstructions` —
  always present (`{entity, count, arrows, members}`), one DTO per family;
  §5 human lines, one per family:
  `obstruction family <entity>: <n> witness(es) across arrows <a1, a2>`.

## Anti-goals

No cohomology math (no H¹, no Čech), no new finding kind, no persistence, no
schema refusal beyond agree's existing partial-overlap rule, no composition
path — the `check a b (composition path)` clause is superseded by the
composition follow-up bead (`catherine-svn` chain).

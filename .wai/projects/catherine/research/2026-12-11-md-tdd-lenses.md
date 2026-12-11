# MD-TDD — mechanism-driven TDD through lenses and game theory

- **Date:** 2026-12-11
- **Status:** research note — input to the tdd-ro5u / issue-review design track; not adopted
- **Provenance:** catitas corpus conv `6b1aadb9` (Structuring Agent Proof TDD, 2026-12-10, 115K chars); related: `6b1a147f` (tdd-ro5u + issue-review as mechanism design), `6b1ab771` (categorical state machines); synthesis reports in `ak/ryan` `archive/catitas/data/synthesized/` (`bogart-evaluation-thread.md`, `category-theory-data-modeling.md`)

## Problem

Autonomous agents optimize the wrong objective: passing tests. They can happy-path, weaken specs, mock away integration, narrow the spec until it passes, or report unrun tests. Conventional TDD asks "does it pass?"; the mechanism should ask "is there sufficient **independent evidence** that the implementation realizes the original intention — including cases not anticipated?"

## Research anchors

- TDD alone is insufficient (controlled experiment: +18% black-box pass rate, +16% time; external-validity limits).
- **TDD+M** (Roman & Mnich 2021): mutation testing inside the TDD loop → substantially stronger tests. Design principle: reward the agent on whether its **tests detect plausible incorrect implementations** (mutation coverage), not on pass count.
- Oracle problem (Barr et al. 2015): no single oracle suffices; combine executable specs, contracts, metamorphic testing, differential testing, invariants.

## Lens-based spec governance

A lens `get : S → V`, `put : S × V → S` governs updates from derived artifacts back to intent:

- source S = original intent/specification; view V = decomposed requirement, scenario, or contract
- agent proposes a change **to the view**; the system checks the effect on the source and all related artifacts before anything silently moves
- laws are engineering requirements, testable: GetPut `put(s, get s) = s`; PutGet `get (put (s,v)) = v`; PutPut (last update wins, no hidden effects)
- the load-bearing property: a local spec adjustment **cannot justify unrelated semantic changes** — unrelated parts of the source remain untouched
- **prisms** (`match : S → Either E A`, `build : A → S`) model optional/alternative behaviors (conflict absent / detected / auto-resolved / requires human) as structured alternatives instead of one broad requirement

Honest boundary: lenses do not establish correctness. They give disciplined update semantics and traceability.

## Protocol sketch (provisional name: Mechanism-Driven TDD)

Invariants + authority boundaries + evidence requirements on the process itself:

1. tests must exist before implementation and be demonstrably able to fail (RED with teeth — mutation-gated);
2. spec changes flow through the lens: view edits surface as proposed refinements with affected-artifact diffs, never silent overwrites of intent;
3. alternatives modeled as prismatic choices, each carrying its own evidence obligations;
4. evidence quality (mutation score, oracle diversity) is the reward signal — passing an unkillable test scores nothing;
5. provenance links: every acceptance cites the evidence that justified it.

## Open questions for the catherine/tdd-ro5u track

- where the lens lives at what granularity (ticket ↔ spec ↔ test file) so PutGet stays cheap;
- mutation tooling per language/runtime in our pipelines;
- how UNKNOWN/undetermined states propagate into `bd` status and `wai` gates instead of being forced to pass/fail;
- relation to the P8 "rule lens" phase in the catherine plan — same word, different lens; worth a deliberate naming decision.

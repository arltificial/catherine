# Petri nets in catherine — investigation and refusal

**TL;DR:** The catitas/cotorreo corpus investigation of Petri nets (deep-research
conversation `zai/c22ad1a2`) was read against catherine's three-axis value gate.
**Petri-net semantics is refused as a catherine capability.** Three reasons
compound: (1) it lies outside the state-shape domain — firing, marking
arithmetic, reachability, soundness are values, time, and cardinality, which
`docs/VALUE.md` puts out of scope; (2) the corpus's own study already rejected
a Petri-net kernel (45/45 parity across three kernels; the one real defect was
caught by journal invariants, "the net itself looked correct"); (3) the only
PN-shaped claim that lands in a *surviving* value class — evolution of a **net
definition** — is a probe subject, not a capability, and adding it would grow
nothing.

Nothing is added: no object, arrow, predicate, finding kind, or constraint
syntax. This is a decision record with its evidence; the refusals below are
binding on the backlog.

## Question

Can the Petri-net semantics investigated in the research corpus be modelled in
catherine — and would doing so serve the tool's value proposition?

The second half is the one that matters. `docs/VALUE.md` states the gate: *a
proposed capability that serves none of A (referential agreement), B (schema
evolution), or C (executable limits) is refused by default.* So the question is
not "is a net expressible" but "does any net-shaped capability produce a class
of finding conventional tooling cannot".

## Sources

The corpus is read-only through the `~/cotorreo` alias (cite conversation IDs,
never mtimes).

| Source | What it contributes |
|---|---|
| `zai/c22ad1a2-da0c-4b04-a9d5-d080c0b3715e` | *Independent Deep Research — Minimal, Composable, and Verifiable Workflow Execution*: Petri nets as the **presumed candidate**, tested against state machines, event sourcing, actors, CSP/π/session types, workflows, DAGs. Artifacts `2a_petri_nets.md` (theory ledger), `2b_engines.md`, `2c_alternatives.md`, `2d_ecosystem.md`, `2e_experiments.md`, `results.json` |
| `raw/ct-math-foundations/WAVE.md` | the wave that already **refused** LTL transition contracts and temporal/bitemporal agreement machinery — mirrored in `docs/ref/expressibility-dispositions.md`; the PN refusal is the same species of refusal |
| `ak/catitas/eco-formal-modeling-survey/RESULTS-SYNTHESIS.md` | the decoration test: strip the CT vocabulary; if expressive power and defect-finding are unchanged, the CT framing was decoration |

## What the corpus already concluded

- **REJECT** a Petri-net execution kernel; POSTPONE durable engines
  (`zai/c22ad1a2` §13, Table 13 option D — "general-purpose PN library (new
  tool)": poor on notation and maintenance cost).
- The **only** PN capability with no code-based equivalent is the
  *what-can-happen-next* query (reachability from a current marking) — and it
  is routed to "revisit net fragment as **analysis layer over definitions**"
  (Table 15), with WF-net soundness as a **CI side tool** (PM4Py/TINA), never
  into the execution kernel.
- **Measured null result** (§10.2–10.3): 15 fault-injected scenarios pass under
  all three kernels (PN / FSM / queue — 45/45 arm-cases), and the single real
  defect (effect-id collision on repeated firings) was caught by the *journal
  invariant checker*, "not by any model-level analysis; the net itself looked
  correct".
- **Decidability ledger** (`2a` §1.2, §1.5, §1.7): reachability is decidable but
  Ackermann-hard; coverability is EXPSPACE-complete; classical and structural
  soundness are EXPSPACE-complete (generalised soundness PSPACE-complete);
  two inhibitor arcs or general reset arcs make reachability **undecidable**;
  the polynomial fragments (free-choice, 1-safe) are exactly the ones where a
  small workflow lives.

Two corpus claims bear directly on catherine's side of the ledger:

1. *"Static structural checks are cheap and worth having on definitions; the
   runtime journal invariants are where real defects surfaced"* (§10.3) — the
   defect class catherine serves (definition-level, referential) is the one the
   study found *cheap*, and the class it does not serve is the one that found
   the bug.
2. *"PN gives you the coordination structure for free and analysis; actors give
   you deployment for free and no analysis"* (`2c` §3) — catherine's value
   proposition is definition-level referential agreement and evolution, which
   is the *deployment* side of that trade, not the analysis side.

## The value lens: what this repository has actually measured

The question "does it serve the value proposition" is not answered by argument
here — it is answered by the probe ledger, which records survived/killed
verdicts against **executed** conventional baselines
(`openspec/specs/domain-probes/spec.md`).

**Survived — classes where catherine produced detections the baseline could
not:**

| Ledger entry | Surviving class |
|---|---|
| `coproduct/0003-2709a990` | coverage + disjointness of variants (uncovered row, dual-covered row) |
| `migration/0002-d369140e` | cell-level payload loss, invisible to row-count/checksum dry runs |
| `migration/0003-44f5b6a5` | Δ∘Δ′ ≠ id — non-invertibility with the **unrecoverable element named** ("no conventional migration tool expresses invertibility at all") |
| `rule-lens-extracted/0002-ad7ca53e` | gap/shadow on an **extracted** decision table vs a sampled printed review |

**Killed — classes where the value claim is false at HEAD:**

| Ledger entry | Why it died |
|---|---|
| `falsification/0002-76bd1455`, `falsification/0004-dd215186` | host, a ~40-line trace checker, and a ~60-line Soufflé model all caught D1–D4 with equal-grade witnesses → *"the CT prose framing is decoration on this corpus"* |
| `composition/0002-ee6e97ab` | parity with the hand-merged baseline; the eliminated merge step recorded as a **gap, never a detection claim** |
| `naturality/0002-42f47295` | `distinguish` "answers the wrong question"; contribution is a named gap, not a detection |
| `selector-state/0002-5c22c00e` | the check surface has **no cardinality claim** → 0 findings on 3 known-real collisions |
| `granularity/0002-fffb5a46` | precision 2/69 → 0 findings; "rule NOT validated" |
| every floor control | self-negation discipline: a probe that cannot detect on its floor has nothing to claim |

The rule this record implies — and the one `docs/DESIGN.md` E4 already states as
a *design* boundary — is now *measured*: **instance-level value violations of
declarable claims sit at parity with a 40-line script.** Catherine's value lives
in cardinality/coverage claims over stored references, in evolution with loud
per-cell loss and invertibility proofs, and in executable limits.

## Capability-by-capability reading

| Petri-net capability | Surviving class? | Verdict |
|---|---|---|
| Reachability, coverability, liveness, soundness, deadlock-freedom | none — dynamic, temporal, arithmetic; outside the state-shape domain | **Refused.** Not catherine's job; the corpus routes WF-net soundness to PM4Py/TINA as a side tool |
| Firing relation, enabledness `M ≥ pre(t)`, `M' = M − pre + post` | none — arithmetic over markings | **Refused** (the corpus needed coloured tokens, guards and data-dependent arcs to use PN at all) |
| S/T-invariants (semiflows) | none — linear arithmetic | **Refused** |
| Net **definition shape**: arc typing, dangling refs, place classification, 1-safe marking | parity class → the `falsification/0002` pattern | **Not claimed.** The coverage/disjointness part is already covered by the shipped `coproduct`/`keys` surfaces; no new capability |
| Net **composition** at shared places | the `composition/0002` pattern — merge-step elimination is a *workflow* gain | **Not claimed** as a detection; a workflow gain is named as a gap at most |
| Net **evolution** v1→v2 (place rename/merge, dropped arc, relaxed classification) | **exactly `migration/0002` + `migration/0003`** | **Not a capability — a probe subject.** See below |

The one row that lands on a surviving class is net-definition evolution, and it
lands there because the corpus's own measured Level-A result demands it:
*"migration preserved in-flight state in all three but demanded different
invariants: stable place names (PN)"* (§10.3). "Stable place names across a net
revision" is a schema-map claim, and catherine's surviving migration class —
per-cell loss, and Δ∘Δ′ ≠ id with the offending element named — is the one no
BPMN/XMI diff tool or model checker provides.

## The decision

**Refused (binding on the backlog):**

1. Petri-net *semantics* as a catherine capability — places, transitions,
   markings, firing, and the analysis built on them. Serves none of A, B, C.
2. Any new constraint surface for nets — no "net" object, no counting or
   threshold predicate, no transition relation between instances, no
   reachability surface, no new finding kind.
3. A Petri-net *execution* or *simulation* role of any kind.

**Not refused (so the decision is not a door-closing):**

- **Net-definition evolution as a probe subject.** If the ecosystem ever holds
  real net definitions that are revised, the axis-B probe described below is
  the legitimate way to test catherine's one PN-adjacent value claim. It is a
  probe (pre-registered expectations, floor control, executed baseline arm), not
  a capability — and a `killed` or `inconclusive` verdict is a legitimate
  outcome.
- **External model checkers as side tools.** PM4Py, TINA, or an equivalent
  remain the right home for WF-net soundness and reachability — outside the
  kernel, in CI, as the corpus recommends.

## What would reopen this

The corpus's own trigger table is the right trigger, and it does not point back
into catherine:

- *"Multi-agent research plans need what-can-happen-next operator queries"*
  (Table 15) → the net fragment returns as an **analysis layer over
  definitions**. That layer is a model checker (PM4Py/TINA) plus, optionally, a
  catherine probe on definition evolution. It is not a catherine constraint
  surface.
- *"Regulatory audit of process compliance required"* (Table 15) → static
  WF-net soundness as a CI side tool. Again outside the kernel.

Only a *measured* new value class would reopen the constraint language, and the
bar is the one the ledger already enforces: a probe whose unique detections
survive an executed baseline.

## Evidence commands

```
# the corpus (read-only; cite conversation IDs, never mtimes)
ls ~/cotorreo/raw/_conversations/zai/c22ad1a2-da0c-4b04-a9d5-d080c0b3715e/artifacts/
# the surviving / killed probe verdicts this decision leans on
cat ledger/probes/migration/0002-d369140e.json ledger/probes/migration/0003-44f5b6a5.json
cat ledger/probes/falsification/0004-dd215186.json ledger/probes/composition/0002-ee6e97ab.json
# the gate and the scope definition
sed -n '1,45p' docs/VALUE.md
# the same species of refusal, already recorded
grep -n "ltl-transition-contracts\|temporal-agreement-machinery" docs/ref/expressibility-dispositions.md
```

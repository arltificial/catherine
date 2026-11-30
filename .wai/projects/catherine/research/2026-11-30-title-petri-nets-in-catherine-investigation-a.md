#+TITLE: Petri nets in catherine — investigation and refusal (why)
#+DATE: 2026-11-30
#+OPTIONS: toc:2

* Status
Decision record. The normative, book-visible statement of this decision is
~docs/ref/petri-net-refusal.md~; the governing gate is
~notes/decision-memo-2026-11-24.org~ ("Not doing (and why)"), which now carries
the refusal row. This artifact records *why*, for future readers of the
backlog.

* Question
Can the Petri-net semantics investigated in the catitas/cotorreo corpus be
modelled in catherine, and would doing so serve the tool's value proposition?

* Why this was investigated
The corpus carries a large, high-quality Petri-net investigation
(~zai/c22ad1a2-da0c-4b04-a9d5-d080c0b3715e~, artifacts ~2a_petri_nets.md~
through ~2e_experiments.md~ plus ~results.json~), and catherine is a
constraint-execution workbench whose natural question is always "can this
domain be modelled here". Leaving it unanswered would have left an obvious
future backlog item unexamined.

* Method
1. Read the corpus investigation read-only (cite conversation IDs, never
   mtimes) and extract its decision, its measured results, and its
   decidability ledger.
2. Read catherine's own value surface (~docs/VALUE.md~: axes A/B/C, the gate,
   the state-shape domain definition) and the design's recorded boundary E4.
3. Read the probe ledger (~ledger/probes/*~) as the *measured* answer to
   "does this class of capability produce findings conventional tooling cannot".
4. Score every PN construct against the surviving classes.

* What decided it
- **Scope**: firing, marking arithmetic, reachability, soundness are values,
  time, and cardinality — outside the state-shape domain by
  ~docs/VALUE.md~. The corpus already refused LTL/temporal machinery in the
  ~ct-math-foundations~ wave; this is the same species of refusal.
- **The corpus's own verdict**: REJECT a PN execution kernel (§13, Table 13
  option D); 15 scenarios pass under all three kernels (45/45 arm-cases); the
  one real defect was caught by journal invariants, "the net itself looked
  correct" (§10.3). The only PN capability with no code-based equivalent is
  reachability ("what can happen next"), routed to an analysis layer over
  definitions (Table 15) and to PM4Py/TINA as a CI side tool.
- **The measured value classes**: catherine's surviving detections are
  coverage/disjointness (~coproduct/0003~), cell-level migration loss
  (~migration/0002~) and non-invertibility with the unrecoverable element named
  (~migration/0003~), and gap/shadow on extracted tables
  (~rule-lens-extracted/0002~). Its killed probes are the instance-level
  violation class (~falsification/0004~: parity with a 40-line trace checker
  and a 60-line Soufflé model — "the CT prose framing is decoration on this
  corpus"), the seam class (~composition/0002~), the wrong-question class
  (~naturality/0002~), the no-cardinality class (~selector-state/0002~), and
  the granularity rule (~granularity/0002~).
- **Scoring**: every PN construct except *net-definition evolution* lands in a
  killed class or outside the domain. Net-definition evolution lands exactly on
  the surviving migration class — and the corpus's own measured S11 invariant
  ("stable place names (PN)") is a schema-map claim, so that is a **probe
  subject**, not a capability.

* Outcome
Refused: PN semantics as a capability; any new constraint surface for nets
(counting predicates, thresholds, a transition relation between instances, a
reachability surface); a PN execution/simulation role.

Not refused: (a) net-definition evolution as a probe subject (pre-registered
expectations, floor control, executed baseline arm; ~killed~/~inconclusive~
are legitimate outcomes); (b) external model checkers as CI side tools.

* Revisit trigger
The corpus's Table 15 rows — "what-can-happen-next operator queries" and
"regulatory audit of process compliance" — bring the net fragment back as an
analysis layer over definitions and as a soundness side tool. Neither points
into the kernel. Only a *measured* new value class reopens the constraint
language, and the bar is the ledger's: a probe whose unique detections survive
an executed baseline.

* Residual risk
The refusal could be wrong if net definitions become first-class artifacts in
the ecosystem and revisions of them are frequent — then the axis-B probe below
is worth running, and it would be a probe, not a capability. It cannot be
wrong in the direction of adding PN semantics: no probe in the ledger shows a
net-semantics class that conventional tooling cannot produce, and the corpus's
own measured defect came from trace invariants, not from the net.


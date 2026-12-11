# Catherine feature proposals from the 2026-12-09/10 category-theory corpus threads (rev 2)

- **Date:** 2026-12-11
- **Status:** proposals — nothing adopted, no ticket filed except the defect `catherine-mko`
- **Supersedes:** rev 1 (chat-only, same session), revised after a Rule-of-5 review (verdict NEEDS_REVISION: 3 HIGH, 8 MEDIUM, 4 LOW; TypeSafe-verified HIGHs)
- **Gate:** every proposal names its axis per `docs/VALUE.md`; anything that would widen the constraint language must survive a pre-registered hypothesis against a conventional baseline (three-axis design, lines 38-40; P7 precedent, `README.md:27`)

## Sources (inventory verified against the catitas ledger `index.json`)

| Conv | Shape | Content relevant here |
|---|---|---|
| `6b19f3e7` "Bogart Evaluation" (225K, 10 turns) | main chat | U4 ologs (versioned `ProductProfile`, historical invariant), U5 sheaves, U6 lenses/prisms, U7-U9 cata/ana + 5-valued evaluator |
| `6b1a0648` "(1)" (29K) | ChatGPT branch of `6b19f3e7` at U9 | JS re-run, 8/8 assertions |
| `6b1a06d3` "(1)" (161K) | branch of `6b19f3e7` at U9 | change events, extraction verification, §7 CT table, game theory |
| `6b1ab771` "Categorical State Machines" (11K) | one turn, side question during the TDD thread | literature survey; "what survives composition" |
| `6b1aadb9` "Structuring Agent Proof TDD" (115K) | process thread | §5 lens property ("unrelated parts unchanged") over **spec artifacts**; ends deferring CT modeling from v1 (L3433-3446) |

`6b1aadb9` is **not an independent source** for anything below: the synthesis records the Bogart thread as the origin of the CT vocabulary reused in it (`bogart-evaluation-thread.md:209-211`), and its lens governs spec/contract artifacts, not stored data.

Index note: `transcripts.db` contains none of the three Bogart Evaluation chats (verified by conv_id query). That catitas search reads that index — and therefore missed them for this reason — is `[INFERENCE]`, unchecked.

## Corrections to rev 1

- Σ and Π ship (`core/src/migrate.rs:276,294`; `migrate --direction sigma|pi`). "Δ is only the get direction" was wrong as a description of catherine's migration surface.
- `round_trip` is **not** GetPut: it checks invertibility of a pair of schema maps (Δ along `forward`, then `inverse`; `migrate.rs:364-373`). GetPut (`put(s, get s) = s`) has no executor because catherine has no put.
- Unhandled `(state, event)` cells are raised by the State pattern lens's one-step underconstraint questions (`pattern/state.rs:10-21`), not by rule-lens gaps. Reachability stays unexpressible there by design.
- An unmatched event at a name-glued seam does not surface as dangling: `merge` treats partial overlap as clean (exit 0) and `agree` treats one-sided rows as agreement. The joint `check a b` rejects *any* row-set difference (`row_conflict`, exit 1), which is equality, not inclusion.

## Experiment: which shipped surface states "stored facts may grow but never change"

Fixture (in the shape of U4): objects `Product`, `Country`, `Profile`, `Assessment`; arrows `product: Profile→Product`, `origin: Profile→Country`, `profile: Assessment→Profile`. v1 = one profile `pv1` (origin AR) and assessment `a1→pv1`. Run with catherine 0.7.1.

| v2 scenario | `agree v1 v2` | `check v1 v2` (joint) | `naturality v1 v2` (identity `instance_map`) |
|---|---|---|---|
| append (`pv2`, `a2` added) | exit 0 | `row_conflict` exit 1 | exit 0 |
| modify (`pv1.origin` AR→UY) | disagreement, exit 3 | `row_conflict` exit 1 | `violation` with witness, exit 3 |
| delete (`pv1` replaced by `pv2`) | **exit 0 (silent)** | `row_conflict` exit 1 | `unknown_map_target` error, exit 1 |

Reading: the three surfaces implement three different relations. The joint check is **equality**, `agree` is **agreement on the overlap**, and `naturality` with an identity map is **inclusion with values preserved**. The last is exactly the append-only historical invariant.

Defect found on the way: in the delete row, `a1.profile` moved from `pv1` to `pv2` and `agree` stayed silent. It compares reference targets by dense index (both rows are index 0); with `pv2` at index 1 it reports the disagreement. Filed as **`catherine-mko`** (P1 bug, repro in the ticket).

After the fix (`cd54fcd`), `agree` in the delete row reports the re-pointed `a1.profile` (`pv1` ≠ `pv2`, exit 3). The deletion of `pv1` itself is still silent, because rows present on one side only count as agreement. So the conclusion stands: `agree` cannot state "no historical row disappears".

## P1 — Frozen facts: the append-only historical invariant (axis B)

**Source:** `6b19f3e7` U4 — "changing a product must not silently change the facts behind yesterday's regulatory assessment".

**Status today:** mostly expressible. `naturality` with an identity instance map passes appends, reports in-place modification as a witness-bearing violation, and refuses deletion. The measured gaps:

1. **No subset.** The instance map must be total over every object (`incomplete_instance_map`). You cannot freeze `Profile` while `Assessment` legitimately changes.
2. **Deletion is not a finding.** It surfaces as the construction error `unknown_map_target` (exit 1), the same exit class as a malformed document. CI cannot tell "a historical fact vanished" from "the input is broken".
3. **No dependents.** Nothing connects a naturality break to the assessments resting on the changed fact. Backward reachability already computes them: `query v1 --seed Profile#0 --follow profile --direction backward` → `Assessment#0, Profile#0`. The caller has to chain the two runs by hand, using dense ids.
4. **Schema change between versions.** Migration naturality (`catherine-kw9.2`, `naturality_migration.rs`) runs across a schema map (`fixtures/migration/naturality_commuting*.ct.json` exit 0, `…noncommuting*` exit 3). It has not been tried on this pattern.

**Authorized corrections:** model a correction as an appended row plus a `corrects: Profile → Profile` arrow. Appends pass the invariant, and the correction stays a stored, witnessed reference. No catherine feature is needed; the change-event taxonomy belongs to `bogart-x5ow`.

**Pre-registered hypothesis H-P1.** On real bogart snapshot pairs, the identity-map naturality check plus backward `query` from each changed row yields the changed or deleted historical facts **together with their dependent assessments**.
- **Baseline:** per-table checksum, a row diff, and a hand-written SQL join from changed rows to assessments.
- **Survives** only if catherine returns the dependent set with witnesses where the baseline needs bespoke SQL per schema, measured on at least 3 snapshot pairs.
- **Killed** if the baseline yields the same dependent sets at comparable effort, or no historical fact changes across the pairs. Then: model it conventionally, no feature.

**Features unlocked only if H-P1 survives:**
- (f1) frozen-subset scoping for naturality (gap 1);
- (f2) deletion as a witness-bearing finding instead of a construction error (gap 2).

Whether f2 reuses `dangling` or needs a new kind is open. A new kind would need its own gate argument.

**Test shape:** the four fixtures above.
- append → exit 0;
- modify → exit 3, `violation` naming `origin` at `Profile pv1`;
- delete → after f2, a finding naming `Profile pv1` (today: `unknown_map_target`);
- with `Profile` frozen and `Assessment` mutable, a changed `a1` is ignored and a changed `pv1` is reported.

## P2 — Edit-locality on `diff` (axis B), hold

**Source:** `6b1aadb9` §5 only: a local spec adjustment must not justify unrelated semantic changes. This concerns spec/schema edits, which is a `diff` question, unlike P1.

**First step, done 2026-12-11:**
- `diff --json` returns one document-level outcome (`weakened` / `equivalent-in-scope` / `cosmetic` / `unknown`) and one separating witness. Its findings name the v1 equations that witness violates, by index (`fixtures/schema_diff/weakened`, `--rows Node=2` → `outcome: weakened`, one `violation` with `equation: 0`).
- A declared scope is therefore partly a consumer-side filter: map each violated equation index to the objects it ranges over.
- It is not a complete filter `[INFERENCE, untested]`. One witness exposes only the violations it happens to hit, so a weakening outside the scope can hide behind one inside it.

**Hypothesis:** given v1, v2 and a declared edit scope (objects/arrows), report **every** v1 constraint v2 drops outside the scope, each with its own witness. That needs per-constraint attribution, which the `diff` payload does not expose today. `schema_diff/dropped.rs` already produces a verdict per accepted constraint (`classify`, lines 210-220), and that is the machinery to evaluate.

**Test shape:** a v1/v2 pair where the declared edit weakens an equation on X and an undeclared edit weakens an equation on Y. The run must report Y with its own witness, even when a single document-level witness would only hit X.

Lower priority than P1: one source, and that source is a process thread.

## P3 — Updating through a view (lens put), deferred

Catherine has get-like (Δ) and push-forward (Σ, Π) migrations but no put. GetPut, PutGet and PutPut therefore have no executor, and `round_trip` is not a substitute.

U6 itself warns that a lens is "not automatically appropriate for translating between independent authorities" (`6b19f3e7` L4156); that case is `agree`/composition territory.

**Revisit trigger:** a concrete bogart case where a derived view (e.g. a customs-facing projection of `ProductProfile`) is edited and must be written back to the canonical source.

## P4 — Pilot probes in the bogart domain (axis A, evidence only, no features)

- **Differential extraction** (`6b1a06d3` U1, validator layer C). Compare two extractors' outputs over a shared sub-schema.
  - `agree` alone is blind to dropped records, the headline failure in `6b1a06d3` U1/U4 ("no page silently disappears", "silent content loss"). Pair it with a completeness side: the joint check (row sets must be equal) or identity-map naturality from a declared index object.
  - Was blocked by `catherine-mko`; fixed in `cd54fcd`.
- **Glued transition tables** (`6b1ab771`). Neither name-gluing nor the joint check states "A's outputs ⊆ B's inputs": the joint check demands equality, merge/agree ignore one-sided rows.
  - Model the interface explicitly as a total arrow `emit: AOutput → BInput` in a seam document, so an unaccepted output dangles.
  - Machine dynamics (bisimulation, feedback, reachability) stay refused, the same kind of refusal as Petri nets and LTL.

## Out of catherine scope, with existing owners

| Idea | Owner |
|---|---|
| 5-valued requirement evaluator, cata/ana/hylo, versioned aggregation policy (`6b19f3e7` U7-U9) | `bogart-ugme` |
| Change-event taxonomy: corrigendum, amendment, repeal… (`6b1a06d3` U0) | `bogart-x5ow` |
| Extraction quality certificate (`6b1a06d3` U1-U2) | `bogart-r04o` |
| Verification game (`6b1a06d3` U5) | `bogart-i4sg` |
| Sheaf/site machinery, temporal agreement, provenance semirings | refused rows in `docs/ref/expressibility-dispositions.md` |

## `catherine-wan` re-scope (applied 2026-12-11)

- Q1-Q3 (lens granularity in the process, mutation tooling, UNKNOWN in bd/wai gates) moved to **charly-vibes/wai** as **`wai-roh2`**. wai owns the TDD → ro5u pipeline template: `tdd-ro5` in `.wai/resources/pipelines/tdd-ro5.toml`, installed as `tdd-ro5u` in kaya; see `docs/adr/0002-pipelines-are-core-workflow.md`.
- Q4 (naming) stays in catherine: `catherine-wan` now covers only that. Use "spec lens" for the get/put concept, never bare "lens", and add a glossary note in `docs/THEORY.md` §7 that rule and pattern lenses are analysis views, not bidirectional lenses.
- Catherine's own candidate from that thread is P2 (on hold, not part of `catherine-wan`).
- `catherine-mko` (the `agree` defect found by the experiment) is fixed in `cd54fcd`, which unblocks the differential-extraction probe in P4.


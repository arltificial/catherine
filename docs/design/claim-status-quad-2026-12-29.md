# The claim status quad over catherine labels (beads `catherine-25y`)

Purpose: pin how the serving-side claim status quad — established,
refuted, unknown, conflict (Claude session 98fe9118, turn 3; retrieval
`catitas show 98fe9118`) — maps onto catherine's epistemic labels and the
authority surface, fix what "conflict" means when two sources disagree,
and register the one expressibility-dispositions row this capability
flips.

Responsibilities: classify a claim record (`ClaimSupport` under an
`AuthorityRule`) into the statuses the kernel can honestly name; state
the classification law relating `status` to `accept`; prove refuted
unrepresentable kernel-side; and pin the vacuity diagnostic that gives
the check surface its first visible non-answer, with the flip of
`vacuous-clean-instances` as the landing task.

Rationale: the quad was proposed for Bogart's serving layer, where an
answer may be backed, contradicted, unresolved, or exhausted. Catherine's
kernel already carries the weight vocabulary — `EpistemicLabel`
(exactly `executed`/`hypothesized`/`unknown` constructible, `proved`
deliberately absent, `crates/catherine-engine/src/findings.rs`) and the
vgp acceptance surface (`Decision::{Accepted, Rejected, Untested}`,
`ClaimSupport`). Without a pinned mapping, the serving quad would be
re-invented per consumer, and the most dangerous arm — refuted — could
grow a kernel constructor that lets silence impersonate a negative
result.

Date: 2026-12-29. Scope: a `ClaimStatus` classification in
`crates/catherine-core/src/rule_lens/authority.rs` beside the vgp
stubs, red-gated by `crates/catherine-core/tests/claim_status_red.rs`;
the check-surface vacuity warning and the disposition flip land via the
opened spec `add-claim-status-quad`.

## Problem

Transcript 98fe9118 t3 proposes one status on every answer:
**established, refuted, unknown, conflict** — where "not true" is only
allowed when nothing we could still load would make the statement true
(refuted requires a declared-complete source), and conflict is the
practical arm for sources that disagree. Catherine's kernel reports
findings, not claim statuses: a held fact is silence, a failed
constraint is a `violation` whose witness carries both disagreeing
sides, an unanswered question is `hypothesized`, a scope-bounded
non-answer is reserved for `unknown`. None of these four shapes can be
read off a claim record today, and the kernel has no source-completeness
concept — so the quad cannot be imported verbatim. It must be mapped,
with one arm deliberately left out.

## The mapping

| Serving quad (98fe9118 t3) | Catherine kernel representation | Guard |
|---|---|---|
| established | `Decision::Accepted` under the declared `AuthorityRule` — every required source confirmed; kernel-side, an accepted constraint verified over a non-empty scope (`data.scope` names what ran) | never fabricated from silence |
| unknown | `Decision::Untested` (a required source has no recorded stance) and its check-surface twin, the vacuity case: an accepted equation evaluated over zero rows (`data.scope.equations_over_zero_rows`) | the honest arm: an explicit non-answer, never a silent accept or reject |
| conflict | `ClaimStatus::Conflict` — at least one required source confirmed and at least one required source denied; kernel-side analog at the findings layer: an executed `violation` whose witness carries both sides (two paths disagree on a row — the citation-format mismatch family of t2) | witnesses already carry evidence; conflict is a status, never a sixth finding kind or a severity |
| refuted | **unrepresentable** | `Decision::Rejected` means *a required source is recorded denied* — one recorded refusal sinks the claim while others may be silent. That is incomplete negative evidence, not exhaustion. Refuting requires declared-complete sources; the kernel has no such declaration, so no constructor can produce refuted. If a later wave adds a completeness surface, refuted becomes constructible only through it |

The quad's fourth arm is therefore not modeled kernel-side: catherine
represents the quad as a **triad plus an invariant**. Bogart serving
derives refuted only over its own declared-complete list, outside the
kernel — the transcript's own framing ("if you declare a source
complete, 'refuted' becomes possible").

Two vocabulary notes. `hypothesized` stays outside the quad: it labels
proposed constraints — questions under review — and the quad classifies
accepted claims, not open questions. `proved` stays reserved for the
Lean twin's territory, exactly as the label type already documents.

## Conflict semantics

Conflict is a property of the claim **record**, evaluated before
acceptance, scoped to the authority: a claim conflicts iff, among
`requires_sources`, some source is confirmed and some source is denied.
Disagreement outside the required set stays on the support list and
never flips the status — the authority table names who must be
confirmed, and the status answers for them. One recorded denial among
confirmations yields `Conflict` while `accept` returns `Rejected`:
the acceptance rule sinks the claim, and the status says *why* — the
sources disagree — instead of letting a disagreement masquerade as a
settled rejection.

Conflict does not distribute over conjunction, and must not: with A
(s1 confirmed, s2 denied) and B (s2 confirmed only), the composed
record has `confirmed(A∧B) = ∅`, `denied(A∧B) = {s2}` — A conflicts,
their conjunction does not (it is a denial without any confirmation).
Statuses classify records; acceptance composes records via the vgp
composition law (`conjunction`), so the acceptance law
`accept(A∧B) = accept(A) ∧ accept(B)` is untouched. Established *does*
distribute — it is `accept == Accepted` — which is the law restated at
status level.

## The classification law

`status(rule, support)` is `accept` refined by one recorded bit — the
existence of a required-source confirmation on a rejected claim:

- **Established** ⇔ `accept(rule, support) == Accepted` (including the
  vacuous rule whose `requires_sources` is empty: nothing is required,
  so the claim is established — the vgp note's vacuous coordinator);
- **Conflict** ⇔ `accept == Rejected` ∧ some required source is
  confirmed (a required source is denied and the sources disagree);
- **Unknown** ⇔ everything else: no denial but a required stance
  missing (`accept == Untested`), or a denial with no confirmation on
  record (`accept == Rejected`).

The third row is the semantic point: a denial without completeness is
an open question, and the only honest name for it is unknown. Silence
never counts as a negative.

## The expressibility flip

The quad is an expressibility claim about catherine, and one
dispositions row is its flip target: **`vacuous-clean-instances`**
(docs/ref/expressibility-dispositions.md, `gap`). Its limitation — a
zero-row instance checks clean with no warning; an equation evaluated over zero rows is never evaluated (`vacuous-clean-instances`) —
is exactly the t2/t3 rule that *no comparison may look like success*:
untested must be visible. The landed
execution-scope floor already counts the vacuity
(`data.scope.equations_over_zero_rows`) but reports it as payload, not
as a diagnostic, so the row's case still observes clean silence at HEAD
(verified 2026-12-29: `catherine check zero_rows_instance.ct.json` →
exit 0, no findings, no warnings).

The flip follows the documented protocol and lands **with the
capability, in the same change** (`add-claim-status-quad`): the check
surface emits a deterministic vacuity warning naming each accepted
equation whose domain binds zero rows (sorted, canonical `eq-N` ids;
exit stays 0 — an unknown is a non-answer, never a failure), the row's
Verified HEAD observation cell updates to the new envelope, the
Disposition cell flips to `closed`, and the Sealing evidence names this
spec and its red test. This note flips no cell: the suite is executable
in both directions, so a `closed` row whose fixture still shows the
limitation fails the suite it serves (the vgp note's precedent —
`sheaf-site-machinery` stays `gap` and nothing here touches it).

## API shape

```text
ClaimStatus { Established, Unknown, Conflict }   // no Refuted arm, ever
status(rule: &AuthorityRule, support: &ClaimSupport) -> ClaimStatus
```

`ClaimSupport`, `AuthorityRule`, `Decision`, `accept`, `conjunction`
are unchanged; `status` reads them and adds no state. The invariant is
type-level: refuted is not a variant, so the kernel cannot fabricate
exhaustion — the same discipline that keeps `proved` outside
`EpistemicLabel`.

## Edge cases and limitations

- Every required source silent → `Unknown` (`accept == Untested`);
  every required confirmed → `Established`; these are the law's two
  degenerate rows and the red test pins both beside the conflict rows.
- A required source both confirmed and denied is a fourth stance the
  vgp design excludes (`confirmed ∩ denied = ∅`); its enforcement
  remains the implementing wave's task and `status` assumes it.
- The vacuity warning names equations only. Keys, coproducts, and
  pullbacks over empty domains are covered by
  `data.scope.constraints_checked` and stay out of this change —
  widening the warning is a separate, evidenced step, not scope creep
  absorbed here.
- `status` is claim-layer only. Per-fact holds/fails/untested over
  external data is the sibling spike `catherine-g8z` (the SQL check
  emitter), which consumes the same triad semantics from the report
  side; the two specs share the vocabulary, not code.

## Public-surface discipline

One enum, one function, appended to the vgp module: no new dependency,
no serde encoding, no findings-taxonomy change, no sixth kind, and the
stubs compile with `todo!` bodies referencing this note, red-gated by
`tests/claim_status_red.rs` `#[ignore]`d at HEAD — un-ignoring runs the
`todo!`s, that is the gate. The vacuity warning and the disposition
flip are spec tasks, not spike code.

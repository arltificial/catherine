# Authority rules over source-tagged claims (beads `catherine-vgp`)

Purpose: pin the acceptance-rule kernel surface for source-tagged
claims before it exists — which rule shapes are sound and why.

Responsibilities: define the claim-support record and its conjunction
composition law, state the acceptance law (acceptance distributes over
conjunction), and fix the API (`SourceId`, `ClaimSupport`,
`AuthorityRule`, `MajorityRule`, `Decision`, `conjunction`, `accept`,
`accept_majority`) with per-decision semantics.

Rationale: without distribution, a checker clearing two claims
separately can still sink their conjunction, so per-claim and joint
verdicts disagree; the exhaustive 3-source check leaves only the
named-source all-must-confirm family, with the majority rule kept as
its counterexample fixture.

Date: 2026-12-29. Scope: a minimal acceptance-rule kernel surface in
`crates/catherine-core/src/rule_lens/authority.rs`, red-gated by
`crates/catherine-core/tests/authority_rule_red.rs`.

## Problem

Evidence arrives as claims tagged with the sources that took a stance: a
claim record says which sources confirmed it and which denied it. An
acceptance rule turns a claim record into a decision. The question this
note settles: which rule shapes are sound — and the answer is one family,
the named-source all-must-confirm rules, because acceptance must
distribute over conjunction.

## Formal statement

Let a *claim support* be a partial record: for each source, `confirmed`,
`denied`, or no recorded stance. For the conjunction A ∧ B of two
atomic claims, the support composes pointwise per source:

- confirmed(A∧B) = confirmed(A) ∩ confirmed(B) — a source backs the
  conjunction exactly when it backs both conjuncts;
- denied(A∧B) = denied(A) ∪ denied(B) — a source that denies either
  conjunct asserts a negative stance on the conjunction;
- a source silent on either conjunct is silent on the conjunction.

Soundness condition (the acceptance law): **acceptance must distribute
over conjunction**,

    accept(A AND B) = accept(A) AND accept(B)

for all claims A, B. Without it, a checker that clears two claims
separately can still sink their conjunction (or clear a conjunction
whose parts fail), so per-claim and joint verdicts disagree — the same
shape the rule lens refuses elsewhere (a rule table is checked jointly,
not per rule).

## The exhaustive check over 3 sources

Fix a source pool of three, {s0, s1, s2}. Restrict to rules that read
only the confirmation vector x ∈ {0,1}³ (bit i = si confirmed), i.e.
maps f: {0,1}³ → {0,1}. The composition law above makes the conjunction
support's confirmation vector x∧y (bitwise), so the acceptance law
becomes the meet-homomorphism condition:

    f(x AND y) = f(x) AND f(y)   for all x, y ∈ {0,1}³.

Brute force over all 2⁸ = 256 such maps (checked programmatically while
writing this note) leaves exactly **9** distributors:

- 8 are the coordinate conjunctions x ↦ ∧_{i∈S} x_i for each subset
  S ⊆ {s0, s1, s2} — precisely the named-source all-must-confirm rules
  (S = ∅ is the vacuous rule that accepts everything);
- the 9th is the degenerate never-accept rule (f ≡ 0), which accepts
  no record at all and is excluded from the kernel surface.

Every quorum rule fails: quorum 1 (any one source confirms) and quorum
2 (majority of three) are both absent from the survivor list; quorum 3
over a three-source pool is the all-must-confirm rule for that pool,
which survives as the S = {s0,s1,s2} coordinate conjunction. So the
only non-degenerate sound family is exactly what the kernel adds:
`AuthorityRule { name, requires_sources }` with acceptance = every
named source confirmed.

## The majority counterexample

Provenance: from Claude session 98fe9118, turn 3 (retrieval catitas
show 98fe9118), recorded here as the fixture the red test pins.

Pool {s1, s2, s3}, quorum 2. Every source took a stance on every atomic
claim, so each record below is total:

- Claim A: s1 confirmed, s2 confirmed, s3 denied → |confirmed| = 2 ≥ 2
  → **Accepted**.
- Claim B: s1 confirmed, s2 denied, s3 confirmed → |confirmed| = 2 ≥ 2
  → **Accepted**.
- Claim A∧B: confirmed = {s1} ∩ {s1,s3} = {s1}; denied = {s3} ∪ {s2}
  = {s2, s3}; silent = ∅ → |confirmed| = 1 < 2, and the silent pool
  members cannot lift the vote to quorum (1 + 0 < 2) → **Rejected**.

Both conjuncts carry majority approval; their conjunction does not.
Pointwise majorities over conjuncts are not a majority over the
conjunction, so a majority rule violates the acceptance law, and the
kernel refuses the family. `MajorityRule` exists in the API only as
this counterexample fixture — the red test's first case — never as a
sound acceptance rule.

## Mapping onto rule_lens vocabulary

The lens (openspec change `add-rule-lens`) analyzes rule tables as
subobjects of a declared finite domain X: each rule has a region R_i ⊆
X, and the policies `PriorityOrder`/`FirstMatch` cut effective regions
E_i, surfacing the four bug classes gap/overlap/shadow/derivable. A
majority-style rule does not fit that shape twice over:

1. Its region is not a function of the input. Whether a row's claim is
   accepted depends on the *evidence record* (other sources' stances),
   not on the row alone, so R_i is not a fixed subset of X and the
   region machinery never gets a stable predicate to evaluate.
2. Where two majority rules' acceptances intersect, the lens sees the
   intersection as `overlap` (or a `DeclaredDisjoint` violation), and a
   lower-priority rule whose acceptance is swallowed wherever the
   higher one fires shows up as `shadow`. That is exactly the right
   report: the lens surfaces a non-distributive rule as the overlap /
   shadow structure of a table, rather than gaining a sixth kind or a
   probabilistic resolution policy.

Conversely, the named-source all-must-confirm rule is conjunctive, so
its accepted set for a conjunction is the intersection of the accepted
sets — the same intersection shape the lens already reports. The
authority module therefore keeps the lens's vocabulary and adds no
policy, no sixth finding kind, and no redefinition of a region.

## Anti-goal: no sheaf/site machinery

This wave adds no sheaf or site structure — no sections, no gluing, no
site coverage over instance knowledge. That machinery is the refused
row `sheaf-site-machinery` in
`docs/ref/expressibility-dispositions.md` (refused by the
ct-math-foundations wave as speculative), and this note leaves the row
`gap`: nothing here flips it, because the acceptance law above is a
theorem about the rules the kernel admits, not new coverage machinery.
A future wave that wanted per-source compatibility-of-local-knowledge
would have to reopen that row through the flip protocol; this design
deliberately stays below it.

## API shape

```text
SourceId(pub String)
ClaimSupport { confirmed: BTreeSet<SourceId>, denied: BTreeSet<SourceId> }
AuthorityRule { name: Ident, requires_sources: BTreeSet<SourceId> }
MajorityRule { name: Ident, pool: BTreeSet<SourceId>, quorum: usize }  // counterexample fixture
Decision { Accepted, Rejected, Untested }

conjunction(left, right) -> ClaimSupport
accept(rule, claim_support) -> Decision
accept_majority(rule, claim_support) -> Decision   // fixture only, never sound
```

Decision semantics pinned by this note (the stubs' doc comments repeat
them):

- `accept` (all-must-confirm): **Rejected** when some named source is
  recorded denied (one recorded refusal of a required source sinks the
  claim even if others are silent); **Accepted** when every named
  source is confirmed — support from sources outside
  `requires_sources` never contributes; **Untested** otherwise (some
  required source has no recorded stance and none denied).
- `conjunction`: the pointwise composition law of the formal statement.
- `accept_majority`: **Accepted** when |confirmed ∩ pool| ≥ quorum;
  **Rejected** when quorum is unreachable even if every silent pool
  member confirmed (|confirmed ∩ pool| + |silent ∩ pool| < quorum);
  **Untested** otherwise.

Sets are `BTreeSet` so decisions are order-free and reproducible, per
the kernel's no-`HashMap`-in-data discipline.

## Edge cases and limitations

Constructors must enforce `confirmed ∩ denied = ∅` — a source recorded
in both sets is a fourth stance the design excludes; if one ever occurs
it counts as unconfirmed (neither), and `accept_majority` must not
count it as a confirmation vote. Enforcement of this invariant lands in
the implementing wave, not this note.

## Public-surface discipline

This is a new public kernel surface, kept at deliberately low
complexity: one module, six items plus the fixture, no new dependency,
no serde encoding (a producer lands before any JSON contract does, and
the findings taxonomy stays untouched), everything under the repo's
file-size cap. The stubs compile with `todo!` bodies referencing this
note; the red tests are `#[ignore]`d at HEAD and compile against the
signatures, so the tree stays green while the gate stays red by intent.
Un-ignoring them runs the `todo!`s — that is the gate.

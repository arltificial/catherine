# Using catherine — agents, humans, and the honest boundary

Status: usage guide v1 (2026-11-11) · audience: anyone about to point catherine
at a problem — human, or an agent with a shell. Companions: `PROPOSAL.md`
(why), `THEORY.md` (the mathematics), `ref/category_theoretic_modeling_
methodology.md` (the modeling procedure), `DESIGN.md` §5 (validation plan).
The normative constraints surface is [VALUE.md](VALUE.md): the three axes
(A referential agreement, B schema evolution, C executable limits), the
refusal gate, and the state-shape-domain definition — where this guide and
VALUE.md disagree, VALUE.md wins.

> **Epistemic status of this document.** The runs in §Probe evidence are
> **EXECUTED** — captured from the shipped CLI on 2026-11-13 and cited to
> the ledger entries they produced. The worked examples below are
> **ILLUSTRATED**: the equipment sketch predates the `.ct.json` format and
> is not runnable, and the pullback square is correct-format prose rather
> than a shipped fixture. Neither may be cited as EXECUTED.

## The one mental model

You write a **model document** (`.ct.json`: a schema — objects, arrows, path
equations — plus an instance: rows). catherine **executes** the declared
constraints against the instance and returns **finding-typed diagnostics,
each carrying the row or path that proves it** — or an honest
`UNKNOWN {scope}` where bounded search could not decide. Then you refine.
The loop is seconds, local, offline, deterministic: same input, same
findings, always (E5).

```
propose (.ct.json) → catherine check → findings with witnesses → refine → …
```

LLMs propose; this tool evaluates (C5). It never guesses, and every answer
carries its justification status: PROVED / EXECUTED / ILLUSTRATED /
HYPOTHESIZED / UNKNOWN.

## For agents

### Recipe A — model a requirement before building it

You are about to implement a feature described in prose. Before writing code:

1. Restate the domain as objects and arrows ("Assignment has `staff` and
   `equipment`; each belongs to a `Unit`"). Record ambiguities as UNKNOWN —
   do not resolve them silently.
   **Arrow granularity (EXECUTED, structural claims only):** declare one
   arrow per **stored, independently writable** reference. Before you model,
   name the storing column for each arrow; if more than a third have none,
   you are modeling the plan, not the system — stop. This governs
   *structural* claims: a storage-only model is blind to derivation and
   selection defects (executed negative test, 2026-11-13), so declare those
   relations explicitly instead of dropping them. Full rule, limits and the
   measurement: `ref/ct_methodology_playbook.md` §2. Sealed 2026-11-25
   (ticket `catherine-kw9.3`): the `granularity` lint enforces the
   calibrated form — arrows over `ceil(4.5·√rows)` triggers the cap finding,
   and over a third of arrows without a `schema.stored` entry names them —
   enforced in `catherine check` (crates/catherine-cli/src/granularity.rs),
   kata-calibrated silent.
2. Write the smallest schema that captures the *claims* the requirements
   make, plus a tiny instance of what they *imply* (3–10 rows, including
   one deliberately awkward row).
3. `catherine check model.ct.json`
4. For each finding, act on its type — see the finding table below.
5. Iterate until the findings are quiet or the remaining UNKNOWNs are real
   domain questions. **Those questions are the deliverable** — modeling
   forces spec questions nothing else asks (C6; kata-8's holdout failure
   exposed a genuine spec ambiguity).

### Recipe B — verify code claims against a model

You generated code that "implements the rules." Encode the rules as path
equations, extract a small instance of what the code actually produces (rows
in a fixture, a table dump), and check. A `violation` finding is a bug with
a witness row — take the row to the code, not a vibe.

### Recipe C — check a refactor before trusting it (P7 + P10)

Refactoring schemas? Run the Δ migration check: it emits **loud lost-data
counterexamples** and unsupported-inverse proofs — the one capability axis
conventional tooling has no counterpart for (E4, kata-10). Schema diffs
classify the edit: `catherine diff old.ct.json new.ct.json --rows Object=4`
reports *accreted* (constraints only added), *weakened* (with a witness
instance the new schema accepts and the old rejects), *equivalent-in-scope*
(no separating instance within the bounds), or *cosmetic* (presentation
only, zero findings). A weakened edit is a finding-bearing run (exit 3).

### Reading the findings

| Finding | Meaning | What to do |
|---|---|---|
| `violation` | a declared equation is false at a concrete row, a declared key (`schema.keys`, 1.3) repeats a tuple, a declared coproduct (`schema.coproducts`, 1.5) leaves a row outside every injection image or in two images, or a declared pullback (`schema.pullbacks`, 1.6) fails one of its three verdicts: `commutes` (an apex row's two leg compositions disagree), `covers` (a fiber pair over a common cospan target has no apex row), or `unique` (two apex rows project to the same pair) | fix the data or the declaration; the witness names the row/equation, the two colliding rows, the row and both covering injections, or the pullback's canonical index with the offending row or pair |
| `dangling` | a declared arrow has no value at a source row — an absent cell or an explicit `null` (a partial map) | fill the missing cell, or make the arrow total if the domain says every row has one. The witness names the arrow and the source row. An arrow naming a row that does not exist is *not* this finding: it is rejected at parse time with a labeled error (exit 1), before any check runs |
| `contradiction` | no instance can satisfy the constraints (bounded search) | the *spec* is impossible as declared; negotiate which constraint yields |
| `underconstraint` | parallel paths exist with no declared equation *(hypothesis)* | a domain question: must they agree, might they, or should they differ? Declare an equation only if the domain says so |
| `redundant` | a declared path is derivable from others | simplification candidate — remove only if observable meaning is preserved. One finding per derivable declaration, so an equation declared twice is named twice (the duplicate declaration is the signal, not noise) |
| `UNKNOWN {scope}` | bounded search hit its cap | the honest answer; widen scope explicitly or record it as unknown. Never reported as "clean" |

**Agent etiquette.** Do not add an equation just to silence an
`underconstraint` — a false equation rules out legitimate states. Do not
report a model as "verified" unless you ran the check and can quote the
output. Do not rewrite the requirements to make the model pass (kata
protocol rule 2: the baseline is frozen before formalisms enter).

### When to walk away yourself

On rule-based or trivial problems (parsing, formatting, scoring rules) the
process rule is: model this conventionally. catherine stays silent on such
problems by design — don't read that silence as a verdict, decide it
yourself — and the FizzBuzz negative control is a release gate (E4: kata-6 killed at a
7-line conditional; the checks worked, the cost didn't). If your problem is
a rule table *above* the triviality floor, the rule lens is the relevant
surface — but only for **extracted** tables (prose/PDF sources no DMN
analyzer ingests). Authored decision tables are commodity (Calvanese et
al., arXiv:1603.07466; Signavio, OpenRules). The extracted-table evidence,
including what the lens adds over a sampled conventional review, is the
probe ledger (`../fixtures/probes/rule_lens/README.md`, entries under
`ledger/probes/rule-lens-extracted/`).

Design patterns have their own named surface: `catherine pattern
<model.ct.json> [--id <pattern>] [--values column=v1,v2,...] [--list]`
runs exactly one registered lens over the model with the same findings
envelope and exit table as `rules`; a lens's `scope` string (printed by
`--list`) is its honesty boundary — coverage-only or parity where the kata
verdict recorded it — an unevaluable surface reports `unknown` with that
scope instead of an empty success, and an unknown id is a labeled usage
error (exit 2). Twelve lenses ship today (adapter, builder,
chain-of-responsibility, composite, decorator, interpreter, memento,
null-object, proxy, state, strategy, visitor), so `--list` is the installed
inventory:

```console
$ catherine pattern fixtures/katas/visitor-sum-types/visitor.ct.json --list
pattern: 12 registered lens(es)
adapter  Adapter — wrapper law preservation · coverage · link-level delegation/field laws; coverage-only
builder  Builder — monoid (accumulation) · order · emitted part traces to a declared step; ...
```

### Recipe D — the seam agreement dbt cannot express

dbt's `relationships` test checks that one column's values exist in
another table (a single-path existence check). It cannot state that two
*composed* paths must agree. catherine can: declare both paths as an
equation and get the offending row.

`crates/catherine-cli/tests/fixtures/seam_multi_path_agreement.ct.json`:
a roll's frame must equal the frame of that frame's first roll
(`roll_frame ≡ roll_frame∘first_roll∘roll_frame`). Every single-path
reference resolves — a per-column FK check passes clean — but the
composed paths disagree at one row:

```text
$ catherine check crates/catherine-cli/tests/fixtures/seam_multi_path_agreement.ct.json --json
{"ok":true,...,"data":{"findings":[{"label":"executed","kind":"violation",
 "witness":{"equation":0,"row":2,"lhs":1,"rhs":0}}]},"warnings":[]}}
```

Honest boundary: parity with FK/relationships testing on single-path
existence (both detect the missing reference); unique on composed-path
agreement, where dbt has no operator. This is a modelling check on a
declarative document, not a drop-in warehouse test — extraction from the
warehouse is your adapter's job (`catherine` does not connect to SQL).

When the halves of the seam live in different documents, pass them
together: `catherine check billing.ct.json shipping.ct.json seam.ct.json`.
The inputs glue over their shared declared names, every input's equations
and keys run over the merged instance, and each finding carries an additive
`source` naming the declaring documents. Overlapping declarations must
agree (`schema_conflict` / `row_conflict`), and a run that shares no names
warns `empty_composition_interface` rather than passing silently. The seam
equation itself lives in one input document; it resolves after gluing and
is rejected when that document runs alone (`unknown_arrow`) unless every
name it references is declared locally. Single-document runs are unchanged.

### Recipe E — verify a given mapping between two instances

The mapping question a sync/ETL job leaves implicit: *does this row map
commute with the schema?* Declare it as data in the source document's
additive `instance_map` section (format 1.4) — a total per-object map of
row names — then run:

```console
$ catherine naturality crm.ct.json warehouse.ct.json --json
{"ok":true,...,"data":{"findings":[{"label":"executed","kind":"violation",
 "witness":{"arrow":"account_owner","source_row":2,"lhs":1,"rhs":0}}]}}
```

Every schema arrow is executed against every mapped row: `map∘a` must equal
`a∘map`, and a break is one `violation`/`executed` naming the arrow, the
source row, and both composed values. The map must cover every row
(`incomplete_instance_map` at the uncovered node), a cell naming a missing
target row is a construction-time `unknown_map_target` error, and the two
documents must have identical schemas (the `distinguish` schema check).
The surface verifies a given map — it never synthesizes or searches for
one. Probe: `ledger/probes/naturality/` (a `distinguish` baseline answers
"instances differ", never "this map cell is incoherent").

### Recipe F — federate a fleet instance (Σ)

The federation question: *what does the union of every repo's config
look like?* `migrate --direction sigma` runs the **Σ pushforward** — the
union: source rows are summed into target rows along the declared
`schema_map`, so one source row fanning out to several targets yields
several target rows. Its two loud failures are on the *target* side:

```console
$ catherine migrate crates/catherine-cli/tests/fixtures/migrate_sigma_fanout.ct.json --direction sigma
```

```text
migrate: ... 1 undelivered target row(s), 1 duplicated source row(s)
undelivered-target-row: Config#3     — no source row delivers this target
duplicated-source-row: Repo#0 → Config#0, Config#1, Config#2 — this source fans out
```

Honest boundary: Σ multiplies (a fanning source row appears more than
once); Δ pulls back and drops (`lost data`, exit 8) — they answer
different questions and report different failures. Without `--direction`
nothing changes: the default is Δ, byte-identical with every pre-existing
invocation.

### Recipe G — state "every ticket has a test" (Π) — and why it is the wrong tool

`migrate --direction pi` runs the **Π pushforward** — the product: for
each target row, the product over that row's fiber. A product over an
EMPTY fiber is the terminal element: Π *invents* a default row where
nothing supplied one, and it says so — one `invented_default_row`
finding naming the target row:

```text
invented-default-row: Config#2 (empty fiber)   — the product invented this row
```

But if your claim is **"every ticket has a test"**, Π is the WRONG tool:
that is a totality claim — a surjectivity condition on the declared map
— and it is already expressible as `keys` + dangling findings. `catherine
check` reports the uncovered ticket as one `dangling` finding; Π reports
invented rows only when a collapsing target's fiber is empty, which
coincides with totality only by accident and reports it for the wrong
reason. Use `check` for totality; use Π when you actually migrate
data *to* a product and must see what the product invented.

### Recipe H — verify a two-hop migration pipeline (compose)

With maps `f: A→B`, `g: B→C` and the composite `h: A→C`, migrating
through `f` then `g` MUST equal migrating through `h`. `migrate --compose
<g.ct.json> <h.ct.json>` runs the composition law over instances: it
computes both migrations from the first document's instance and compares
row spaces and cells; the first disagreement is one `violation` (exit 3)
naming the row and both composed values:

```console
$ catherine migrate pipeline_f.ct.json --compose pipeline_g.ct.json pipeline_h.ct.json --json
{"ok":true,...,"data":{"outcome":"violation","disagreement":{
 "arrow":"r","object":"A2","row":0,"value_object":"A2",
 "one_hop":{"object":"A2","row":1},"two_hop":{"object":"A2"}}}}
```

A budget that expires (`--max-candidates`, the shared scope caps)
returns `"outcome":"unknown"` with the exact scope explored
(`rows_compared`, `cells_compared`) — never a clean pass. The three
documents must meet: `g`'s schema is `f`'s target, `h`'s domain is `f`'s
source and its target is `g`'s (`compose_schema_mismatch` otherwise).
Probe: `crates/catherine-cli/tests/cli_migrate/compose.rs` against the
`gap_suite/migrate_compose_*` fixtures.

### Recipe I — see a model's shape (`diagram`)

`catherine diagram <model.ct.json>` renders the computed structure of a
document: every declared object as a rail annotated with its instance
row count, every declared arrow as a wire between its rails, each
accepted equation as an identified `lhs = rhs` legend row, and the
island partition — clusters of objects no declared populated wire
connects. Nothing is ever silently clean: an object with 0 rows whose
accepted equations still name it renders empty-and-armed; a
disconnected region carries a missing-wire absence annotation. Absence
rides along in every view as labeled note nodes or annotation rows.

Four views of the same projection, selected by `--format` (default
`dot`, the rendering source of truth):

```console
$ catherine diagram billing.ct.json                 # dot (default)
$ catherine diagram billing.ct.json --format mermaid
$ catherine diagram billing.ct.json --format edges  # parseable TSV rows
$ catherine diagram billing.ct.json --json          # the projection envelope
```

`--json` emits the standard envelope carrying the projection itself
(rails with row counts, wires, islands, absence annotations, the
legend) — never a rendered text view, so `--format` combined with
`--json` is a labeled usage error (exit 2). The command is read-only
and never executes checks: a completed render exits 0 even for a
document that would violate under `check`, a parse or build refusal
keeps the shared labeled error (exit 1), and the same document always
renders byte-identically. Rendering stays external — the output is
plain text from templates alone; no renderer is invoked, nothing is
drawn for you.

Output axis: with neither `--json` nor `--human`, output is human text —
by default and regardless of whether stdout is a TTY (the cli spec pins
human-by-default; a CI pipe never silently flips you to JSON).
`catherine.toml` `format = "json"` flips the default to the envelope for
agent loops; an explicit flag always wins.

## For humans

- **Review models like code.** `.ct.json` files live in the repo; they diff
  in PRs; the schema graph and findings are the review surface. The web view
  (P5) is read-mostly: load a model, see the SVG schema graph, the findings
  panel, and the questions the model forces you to answer.
- **The value is thinking pressure.** The act of declaring paths exposes
  questions a back-of-the-napkin diagram hides (Johnson & Dampney's original
  empirical claim, from industrial elicitation; echoed — by a different
  instrument — in kata-8's sealed-holdout failure). The findings panel is a
  checklist of decisions you have not made yet.
- **The modeling procedure is documented separately**
  (`ref/category_theoretic_modeling_methodology.md`): freeze the baseline →
  semantic graph → inspect parallel paths → add only justified constraints →
  attack the model → evolution/views → refactor and stop. The tool executes
  steps 3–5; steps 0–1 and the stopping judgment remain yours.

## What it enables

Each line carries its license (see `PROPOSAL.md` §2):

| Capability | License |
|---|---|
| Invalid states rejected **at construction time**, for every future client of the model — not per-test at runtime | E4 |
| Spec-ambiguity discovery: modeling surfaces questions nobody asked | E4, C6 (kata-8) |
| Migration safety: loud lost-data counterexamples, unsupported-inverse proofs — unique axis, no conventional counterpart | E4, C3 (kata-10) |
| Equivalence-checked simplification: "collapsed 3 constraints into 2, no distinguishing witness" is compliance, proven | `distinguish`, C2 |
| Verified agent work: schema edits classified accreted / weakened / equivalent (P10, gated) | E4 + wild accretion laws (E10) |
| Honest uncertainty: `UNKNOWN {scope}` is first-class; budget exhaustion is never reported as complete not-found | C5, E5 |

## What it does NOT do

Equally load-bearing — each line with its source:

- **No theorem proving, rewriting engines, wiring diagrams, multi-logic
  translation, persistence, or servers.** Release criteria, not aspirations
  (PROPOSAL §3). One reading clause: *rendering from computed structure*
  (the read-only `diagram` surface) is presentation, not diagrammatic
  reasoning — no path calculus, no string-diagram rewriting.
- **Nothing for rule-based logic at or below the triviality floor.** There
  catherine is silent by design, and the process rule is: model this
  conventionally — with a release gate keeping that silence honest (E4,
  kata-6).
- **Never a detection-rate win over a competent conventional test suite.**
  catherine complements tests (construction-time rejection, discovery
  pressure, migration); it does not out-detect them (E4). Keep your tests.
- **Formal consistency cannot detect missing requirements.** A model can be
  satisfiable and still omit a real-world rule (methodology findings
  taxonomy). Missing requirements need adversarial examples, domain
  questions, and independent requirements — use Recipe A's step 5 and the
  methodology's attack step.
- **History-dependent / temporal behavior is a validated expressibility
  limit**, not a target (kata-1/5: partial, recorded as gap — Bowling's
  mid-game scoring needs history the schema cannot see).
- **No Σ/Π migrations yet.** Δ first (P7); Σ/Π only after Δ is validated —
  "Π does not yet" (DESIGN §4.3). Kan extensions are named, gated, not shipped.
- **Pullback squares are executed; general sketch cones are not.** The
  vendored methodology's limit-side step-3 constructions (pullbacks for
  compatibility, monomorphisms for uniqueness; Johnson & Rosebrugh sketch
  data models) are honored only in pullback-square form: a declared
  `schema.pullbacks` entry (format 1.6) is executed against the instance on
  three verdicts, `commutes`, `covers`, and `unique`. Accepted entries are
  constraints; proposed ones report as hypotheses, exactly like proposed
  equations. General limit cones and the monomorphism construction remain
  absent — `schema.cones` is rejected at parse time as `unknown_field`
  (exit 1) — so cone prose stays prose until cones ship. Coproducts are
  declared totality claims and *are* executed: a failed coverage or
  disjointness claim is a `violation`, never a synthesized default row —
  the tool verifies the claim, it does not repair it.
- **No view-update checking.** Whether an update against a model has a
  determinate meaning (the Johnson–Rosebrugh `unupdatable` finding) is
  post-v1; do not promise it.
- **Not a runtime monitor.** Offline CLI, seconds per check, no daemon, no
  coupling to a live filesystem or database (grounded instances are extracted
  *outside* the kernel — bogart's job, C4/E2).
- **No silent anything.** No silent lost data, no silent scope collapse, no
  silently re-run invalid experiments (ledger anti-goal), no silent
  constraint-weakening — the schema diff executes a witness for a dropped
  equation, key, or coproduct (`weakened`).
- **No knowledge-store ambitions.** Claims, lineage, provenance ledgers live
  in bajan/wild, which consume catherine verdicts — catherine emits verdicts
  only (program boundary, `bd memory: program-boundary`).

## Captured runs (EXECUTED, 2026-11-13)

Three real runs, captured from the shipped CLI. They are the evidence the
claim-scoping in `README.md` cites; the ledger entries are
`ledger/probes/migration/0002-06f4dd84.json` and
`ledger/probes/rule-lens-extracted/0002-c3316a38.json`.

Migration lost data — the dropped `RawCapture` table (abridged to the
first three lost rows; the run emits six, one per row, exit 8):

```text
$ catherine migrate fixtures/probes/migration/floor-visible-loss.ct.json --json
{"ok":true,...,"data":{"rows":{"ServingDocument":8,"ServingEdition":4,
 "ServingPage":16},"lost":[{"label":"executed","kind":"lost_row",
 "witness":{"object":"RawCapture","row":0}},{"label":"executed",
 "kind":"lost_row","witness":{"object":"RawCapture","row":1}},
 {"label":"executed","kind":"lost_row","witness":{"object":"RawCapture",
 "row":2}},...]}}
```

Executed check — a committed kata fault fixture, the equation violation
with its witness row (exit 5):

```text
$ catherine check fixtures/katas/bowling-fault-miswired-slot.ct.json --json
{"ok":true,...,"data":{"findings":[{"label":"executed","kind":"violation",
 "witness":{"equation":0,"row":1,"lhs":1,"rhs":0}}]},"warnings":[]}}
```

Rule lens on an extracted table — a widened ZD cap rule shadows the two
later ZD rows (exit 7):

```text
$ catherine rules fixtures/probes/rule_lens/extracted/faults/05-shadow-widen-zona-2022-10.ct.json \
    --values alcance=general,zona_desfavorable \
    --values fecha=2022-10-01,2022-12-01,2023-01-01 --max-candidates 64 --json
{"ok":true,...,"data":{"outcome":"analyzed","findings":[
 {"label":"executed","kind":"redundant","witness":{
  "derivable":["zona_desfavorable_2022_12_01"],
  "reducing":["zona_desfavorable_2022_10_01"]}},
 {"label":"executed","kind":"redundant","witness":{
  "derivable":["zona_desfavorable_2023_01_01"],
  "reducing":["zona_desfavorable_2022_10_01"]}}]}}
```

## Worked example (ILLUSTRATED)

Equipment assignments — the methodology doc's micro-example:

```json
{"objects": ["Assignment", "Staff", "Equipment", "Unit"],
 "arrows": {"staff": ["Assignment", "Staff"],
            "equipment": ["Assignment", "Equipment"],
            "staffUnit": ["Staff", "Unit"],
            "equipmentUnit": ["Equipment", "Unit"]},
 "equations": [["staffUnit", "staff"], ["equipmentUnit", "equipment"]],
 "instance": {"Assignment": [{"id": 1, "staff": "s1", "equipment": "e1"},
                             {"id": 2, "staff": "s2", "equipment": "e2"},
                             {"id": 3, "staff": "s1", "equipment": "e3"}]}}
```

```text
$ catherine check assignments.ct.json
violation: eq-0 staffUnit∘staff ≠ equipmentUnit∘equipment
  at row Assignment#3: lhs=Unit#1 rhs=Unit#2
underconstraint: parallel paths Assignment→Unit via staff/equipment
  have no declared equation? (hypothesis, domain question)
```

Wait — both findings at once? Yes, and that is the point: the violation
proves the declared rule bites (row 3 cross-units), and the underconstraint
asks the question the requirements never answered: *must* staff and
equipment units always agree, or is cross-unit assignment sometimes legal
(temporary delegation? shared equipment?). If the domain says "sometimes
legal," the equation is wrong — remove it and add the `Authorization`
object the requirements were missing. The model did its job: it found the
unasked question before any code existed.

And the anti-example, per the release gate: hand catherine FizzBuzz and the
expected outcome is the verdict "categorical modeling adds nothing here."
If it ever says otherwise, that is a bug in the tool, not a triumph.

### A declared pullback square (ILLUSTRATED)

A pullback is declared as `{"apex", "legs", "cospan", "status"}` (format
1.6): apex `P`, legs `p1: P → A` and `p2: P → B`, cospan `f: A → C` and
`g: B → C`. `accepted` entries are executed; `proposed` ones are
hypothesized. This clean instance exits 0 with `findings: []`:

```json
{"format_version": "1.6",
 "schema": {"objects": ["P", "A", "B", "C"],
   "arrows": [{"name": "p1", "src": "P", "tgt": "A"},
              {"name": "p2", "src": "P", "tgt": "B"},
              {"name": "f", "src": "A", "tgt": "C"},
              {"name": "g", "src": "B", "tgt": "C"}],
   "equations": [],
   "pullbacks": [{"apex": "P", "legs": ["p1", "p2"],
                  "cospan": ["f", "g"], "status": "accepted"}]},
 "instance": {"rows": {"P": ["r1", "r2"], "A": ["a1", "a2"],
                       "B": ["b1", "b2"], "C": ["c1", "c2"]},
   "tables": {"p1": {"r1": "a1", "r2": "a2"},
              "p2": {"r1": "b1", "r2": "b2"},
              "f": {"a1": "c1", "a2": "c2"},
              "g": {"b1": "c1", "b2": "c2"}}}}
```

Its non-commuting twin is illustrative, not a shipped fixture: it keeps
the schema above and replaces only the `instance` section (`B` has one
row, and `r2` maps to it). Save the clean document with this section
substituted as `pullback_square_fault.ct.json` to reproduce the run:

```json
{"instance": {"rows": {"P": ["r1", "r2"], "A": ["a1", "a2"],
                       "B": ["b1"], "C": ["c1", "c2"]},
  "tables": {"p1": {"r1": "a1", "r2": "a2"},
             "p2": {"r1": "b1", "r2": "b1"},
             "f": {"a1": "c1", "a2": "c2"},
             "g": {"b1": "c1"}}}}
```

`r2` breaks `commutes`: `f(p1(r2)) = c2` but `g(p2(r2)) = c1`. The fiber
pair over `c1` stays covered and the apex projections stay distinct, so
this is the only finding (exit 3):

```console
$ catherine check pullback_square_fault.ct.json
violation: pullback-0 P(p1, p2 → f, g)
  at row P#1: lhs=C#1 rhs=C#0
$ catherine check pullback_square_fault.ct.json --json
{"ok":true,...,"data":{"findings":[{"label":"executed","kind":"violation",
 "witness":{"pullback":0,"row":1,"lhs":1,"rhs":0}}]},"warnings":[]}}
```

`pullback` is the canonical index; `row`/`lhs`/`rhs` are dense row ids (`P#1`: `C#1` vs `C#0`).

## Normalizing without losing information

A normalizer — the corpus's "close the rows" step — is trustworthy when
it never loses information: closing must move every row *up* an
explicit refinement order, never sideways or down. Declare the order on
the object (`schema.orders`, a family of agreement predicates: `x ≤ y`
when every predicate `x` satisfies, `y` does too), then let `check`
execute the two laws an equality with a core map cannot state:

- **extensive** — `x ≤ cl(x)` for every row: the witness names the row
  and the predicate its image loses (the "the round trip lost
  something" claim, stated as an inequality at last);
- **monotone** — `x ≤ y ⟹ cl(x) ≤ cl(y)`: refinement survives
  normalization, so specs can be compared after closing, not only
  before.

Idempotence stays an ordinary equation (`cl;cl = cl`). The three
failures are reported separately — a non-idempotent generator, a lossy
truncation, and an order-destroying merge are different repairs.

A document may also declare a **Galois connection** between two ordered
objects: on one order entry, add `"connection": {"peer": "Impl", "f":
"realize", "g": "abstract"}` with `f: Spec→Impl` and `g: Impl→Spec`.
`check` then verifies the round trip `f(a) ≤ b ⟺ a ≤ g(b)` **one
implication at a time**, each with its own witness — a one-sided
failure means a different repair than a both-sided one, so the converse
is never reported when only the forward implication fails.

```json
{"object": "Spec", "closure": "cl_s", "predicates": [["p", "q"]],
 "status": "accepted",
 "connection": {"peer": "Impl", "f": "realize", "g": "abstract"}}
```

With the connection declared, the induced adjunction's triangle laws are
plain two-sided equations that execute — `{"lhs": ["realize",
"abstract", "realize"], "rhs": ["realize"]}` on `Spec` (the unit
`f;g;f = f`) and `{"lhs": ["abstract", "realize", "abstract"], "rhs":
["abstract"]}` on `Impl` (the counit `g;f;g = g`). They state the
round trips collapse to the original arrows — they are **not**
equalities to the identity arrows.

**A note on names.** Where the objects carry no declared order, the
corpus's round-trip laws are **Galois / lens laws**, not adjunctions:
an adjunction between preorders *is* a Galois connection, and the
lens-style save/restore round trip is its unit/counit. Calling those
laws "adjunctions" before an order exists anywhere is the survey's
premature-adjunction trap — declare the order, then the word is earned.

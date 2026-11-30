# Tasks: extend-lean-twin-format19

One red→green arc per minor (beads `catherine-cmk`). `lake build` and
`lake exe lean-parity` are the definition of done for the twin tasks;
`scripts/check-lean-axioms.sh` for the proofs.

## Phase 1 — RED (fixtures before semantics)

- [x] 1. Parity fixtures: `fixtures/parity/identity_arrow` (an
      involution written `[] = ["neg","neg"]` — the empty-LHS case the
      twin drops), `orders_clean` (closed set, silent),
      `order_extensive` (a non-closed row naming the lost predicate),
      `order_monotone` (an ordered pair whose images are unordered),
      `connection_forward`, `connection_converse`,
      `connection_lawful`, each with `expected.json` (route `parse`,
      tables/dangling/typing_violations for `--check-build`)
      - RED evidence: `lake exe lean-parity` exits 1 —
        `identity_arrow` diverges (Rust executes the equation, Lean
        emits nothing); the five findings-bearing orders/connection
        fixtures diverge (`violation witness has no recognized
        variant` aborts the oracle before comparison).

## Phase 2 — GREEN (1.7 domain rule, then 1.8/1.9 mirror)

- [x] 2. `Check.equationLead` + the domain rule: the first non-empty
      side's lead arrow supplies the domain; empty side is the explicit
      identity; `identity_arrow` agrees
- [x] 3. `Schema.Order`/`Connection` + `Mirror` projection, encoding,
      decoding, canonical `(object, closure, predicates, connection,
      status)` order; absent section inert
- [x] 4. `Findings`: the order witness types with the Rust field sets
      and the taxonomy order (extensive < monotone < connection,
      forward < converse, last among violation witnesses)
- [x] 5. `Check.orderFindings`: holdsAt/fiber/walk, extensiveness,
      monotonicity, both connection implications; unresolved cells
      leave verdicts undecided; wired into `check`
- [x] 6. `Parity`: normalize the three witness shapes from the Rust
      envelope and render them from the Lean findings
      - GREEN evidence: `lake exe lean-parity` and `--check-build`
        exit 0 over the grown corpus, `divergences=0`,
        `build_mismatches=0`, rust_checkable increased by 7.

## Phase 3 — proofs + gates

- [x] 7. Restate `EquationApplies` over `equationLead`; prove
      `equation_completeness` against the new guard
- [x] 8. `soundness` sixth disjunct: the order witness's semantic
      predicates + the membership bridge; exclusion theorems keep
      holding; axiom audit list extended for any new public theorem
      - Orders/connection *completeness* is out of scope (design
        Decision 4, the keys/coproduct precedent).
- [x] 9. Gates: `just lean` exit 0, `just ci` exit 0, `ah check`
      green, `pretender check --mode gate` exit 0, `cargo fmt`
      /`clippy -D warnings` clean, `openspec validate
      extend-lean-twin-format19 --strict` valid
- [x] 10. `lean/README.md` reflects the widened surface and fresh
      corpus counts

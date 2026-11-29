# Tasks: add-sigma-pi-migration

Three tickets, one cycle each (kept separate so no ticket exceeds the
one-session ceiling):

- `catherine-7c5` — direction plumbing + Σ (section 1)
- `catherine-y95` — Π (section 2)
- `catherine-aci` — composition law (section 3)

Meter: `just ci` and `ah check --run-tests`.

## 1. Σ — the union, with its two target-side failures

- [ ] 1.1 RED: fixture with (a) a target row whose fiber is empty and
      (b) one source row reaching three targets; `migrate --direction
      sigma` fails, asserting one `undelivered target row` finding for
      (a) and exactly one `duplicated source row` finding for (b) naming
      the source and all three targets; existing `migrate` invocations
      byte-identical (golden).
- [ ] 1.2 GREEN: `--direction` plumbing plus Σ in the migrate runner;
      new finding labels `undelivered_target_row` / `duplicated_source_row`;
      summary prints both counts; exit class matches the lost-data class.
- [ ] 1.3 Refactor: share the fiber enumeration between Δ and Σ so the
      two cannot drift.

## 2. Π — the product, and the default row it invents

- [ ] 2.1 RED: fixture where a target row's fiber is empty;
      `migrate --direction pi` fails, asserting one `invented default
      row` finding naming the target row and stating the fiber is empty;
      the all-witnessed fixture exits 0 with no such finding.
- [ ] 2.2 GREEN: `--direction pi`; a document without `schema_map`
      keeps today's labeled error. Add the negative test that a
      totality claim ("every X has a Y") is NOT reported through pi.
- [ ] 2.3 Refactor: one `Direction` enum owning the three verdict
      functions; runner dispatches without branching on strings.

## 3. Composition law: two hops equal one hop

- [ ] 3.1 RED: `f: A→B`, `g: B→C`, and `h: A→C` where `h ≠ g∘f` on one
      row; composition check fails naming that row and both values; the
      agreeing fixture exits 0.
- [ ] 3.2 GREEN: composition check behind `--compose`; budget expiry
      returns `unknown` with the explored scope, never "clean".
- [ ] 3.3 Docs: `docs/USING.md` recipes — federate a fleet instance
      (Σ), state "every ticket has a test" (Π), verify a two-hop
      migration pipeline (compose).
- [ ] 3.4 Gap suite: add a disposition row for "no Σ/Π" as `closed`
      with the two fixtures as its executable case; `just
      check-gap-claims` green.

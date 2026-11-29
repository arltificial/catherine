# Tasks: add-sigma-pi-migration

Two cycles: Σ (RED → GREEN → refactor), then Π + composition law.
Meter: `just ci` and `ah check --run-tests`.

## 1. Σ — left pushforward invents rows, loudly

- [ ] 1.1 RED: fixture where two source rows map to one target row by
      the declared schema map; `migrate --direction sigma` fails,
      asserting one `invented row` finding per invented target row with
      a witness naming the target row and the source rows that produced
      it; existing `migrate` invocations byte-identical (golden).
- [ ] 1.2 GREEN: `--direction sigma` in the migrate runner; new finding
      labels `invented_row` / `invented_cell`; summary prints invented
      counts; exit class matches the existing lost-data class.
- [ ] 1.3 Refactor: share the row/cell enumeration between Δ and Σ so
      the two cannot drift.

## 2. Π — right pushforward reports unwitnessed rows

- [ ] 2.1 RED: fixture where a source row has no target counterpart;
      `migrate --direction pi` fails, asserting `unwitnessed row` with
      the source row named; the all-witnessed fixture exits 0.
- [ ] 2.2 GREEN: `--direction pi`; a document without `schema_map`
      keeps today's labeled error.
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

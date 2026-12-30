# Tasks: add-declared-completeness

One red→green→refactor arc (beads `catherine-02d`; TDD per repo policy —
the red gate is observed before implementation). Regression suites:
`cargo test` (core parse/canonical/composition suites, analysis agree
suite, CLI agreement + gap suites). Definition of done: arc green, spec
`add-declared-completeness` validated `--strict`.

## Phase 1 — declaration (parser, model, canonical)

- [x] 1. RED: `crates/catherine-core/tests/completeness_red.rs` — run
      against HEAD and observe the named failures: a 1.10 document fails
      `unsupported_version`; a 1.9 document carrying
      `instance.completeness` fails `unknown_field`.
- [x] 2. GREEN parser: bump `KNOWN_MINOR` to 10 with the version-table
      entry; add `RawInstance.completeness: Vec<String>`; validate
      (`syntax_key` for an undeclared object, `duplicate_ident` for a
      repeated name, idents charset-checked); wire through `ModelInput`
      and `build_model` as `Model.completeness: Option<Completeness>`.
- [x] 3. GREEN canonical: emit `instance.completeness` only when
      `Some`/non-empty — the golden fixture corpus keeps its bytes
      (hash-neutrality proof is the suite).
- [x] 4. GREEN engine: `Completeness { objects: BTreeSet<Ident> }` on
      `Model`; fix the full-literal `Model { … }` sites
      (`parse/build.rs`, `tests/roundtrip_hegel.rs`,
      `tests/roundtrip/model_fixture.rs`,
      `tests/projection/builders.rs`) with `completeness: None` — the
      `migrate/compose.rs` sites use functional update and need nothing.

## Phase 2 — absence (analysis, runner)

- [x] 5. GREEN analysis: `Absence { entity, key, declaring_side }` +
      `agree::absences(a, b, names_a, names_b)` per the design note's
      consequence section; sorted `(entity, key, side)`; object-absent
      on the counterpart stays silence; `agree` untouched.
- [x] 6. GREEN runner: `absences` DTO section (`data.absences`, skipped
      when empty), human lines, exit 3 when absences exist; add the 1.10
      fixtures (`completeness_agree_a/b/c.ct.json`) and the integration
      cases in the new `crates/catherine-cli/tests/declared_completeness.rs`
      (own concern, not the composition suite).

## Phase 3 — tidy

- [x] 7. Refactor pass separate from green: dedupe validation helpers if
      the parse wiring duplicated `check_rows` shapes; module docs name
      the surface. `cargo test` targeted suites green; spec validated
      `--strict`.

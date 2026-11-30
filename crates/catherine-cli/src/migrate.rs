//! Purpose: the `migrate` runner (add-delta-migration task 7;
//! add-sigma-pi-migration tasks 2–3) — one execution path for the
//! migration surface: load, run the `--direction` pushforward's verdict
//! (Δ reindex, Σ union, Π product) or the `--compose` composition-law
//! check, render the outcome, and decide the exit.
//!
//! Responsibilities: the same stream discipline as [`crate::run::run`]
//! and the analysis runners (the envelope/payload to stdout, every
//! error to stderr); the migration exit decision — lost data is a
//! finding-bearing run (exit 8, [`crate::cli::LOST_DATA_EXIT_CODE`]), a
//! lossless migration is clean (exit 0); the labeled `no_schema_map`
//! error for a document without a declared map; the composition law's
//! verdict — a violation is exit 3, a budget that expires is `unknown`
//! with the exact scope explored, never clean.
//!
//! Rationale: no second pipeline — the same loader, the same envelope
//! constructors, the same error emission as every other surface. A
//! document without a `schema_map` is not silently an empty migration
//! (that would be a fail-open seam): `reindex` returning `None` means
//! "no migration was declared", and it is reported as a labeled error,
//! the same honesty the negative matrix demands of every surface. Exit
//! codes are computed from the findings present, never from rendered
//! text.

use crate::cli::LOST_DATA_EXIT_CODE;
use crate::dispatch::Ctx;
use crate::render::{self, LabeledError};
use crate::run::{load_model, write_envelope};
use catherine_analysis::bounds::{ScopeCaps, SearchBounds};
use catherine_analysis::schema_diff;
use catherine_core::findings::EpistemicLabel;
use catherine_core::migrate::{self, MigrationFinding, MigrationFindingKind};
use catherine_core::model::{Ident, Model, SchemaMap};
use std::collections::BTreeMap;
use std::io::Write;

/// Which pushforward the run executes. `Delta` is the default reindex
/// (byte-identical with every pre-`--direction` invocation); `Sigma` is
/// the union; `Pi` is the product (catherine-y95). The enum owns the
/// three verdict functions — the runner dispatches on it, never on
/// strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Delta,
    Sigma,
    Pi,
}

impl Direction {
    /// The document spelling of the three executable directions; any
    /// other value is `None`.
    fn parse(text: &str) -> Option<Self> {
        match text {
            "delta" => Some(Self::Delta),
            "sigma" => Some(Self::Sigma),
            "pi" => Some(Self::Pi),
            _ => None,
        }
    }

    /// The direction's migration verdict: the shared transport with the
    /// direction's own finding enumeration. `None` = the document
    /// carries no schema map — not a migration.
    fn verdict(self, model: &Model) -> Option<migrate::MigrationOutcome> {
        match self {
            Self::Delta => migrate::reindex(model),
            Self::Sigma => migrate::sigma(model),
            Self::Pi => migrate::pi(model),
        }
    }
}

/// The unknown `--direction` value's labeled error: the same honesty as
/// every other refused input — named, never a guessed or clean run.
fn unknown_direction(value: &str) -> LabeledError {
    LabeledError {
        code: "unknown_direction".to_string(),
        line: None,
        column: None,
        message: format!(
            "`{value}` is not a migration direction — `delta`, `sigma` or `pi`"
        ),
        hint: "use `--direction delta` (the default reindex), `--direction sigma` (the union) or `--direction pi` (the product)",
    }
}

/// The `migrate` invocation's parsed surface, bundled so the runner and
/// the dispatcher take one argument: the document carrying the map, the
/// `--direction` spelling, the `--compose G H` document pair, and the
/// composition comparison's candidate budget.
pub(crate) struct MigrateRun<'a> {
    pub model_path: &'a str,
    pub direction: &'a str,
    pub compose: Option<Vec<String>>,
    pub max_candidates: usize,
}

/// Execute `model_path`'s declared migration once and render. Returns
/// the process exit code. `quiet` suppresses the human lost-data lines
/// (never the exit decision, never errors, never the machine envelope).
///
/// `direction` is the `--direction` spelling; an unknown value is the
/// labeled `unknown_direction` error, never a guessed run.
///
/// With `--compose G H` the run verifies the composition law instead
/// (catherine-aci): the model's map is `f`, `G`'s map is `g: B→C` and
/// `H`'s map is the declared composite `h: A→C`; the first disagreement
/// between the f-then-g pipeline and the one-hop `h` run is a violation
/// naming the row and both composed values (exit 3), and a budget that
/// expires is `unknown` with the exact scope explored — never clean.
pub fn run_migrate(run: MigrateRun<'_>, ctx: &mut Ctx<'_, impl Write, impl Write>) -> i32 {
    let MigrateRun {
        model_path,
        direction,
        compose,
        max_candidates,
    } = run;
    if let Some(paths) = compose {
        let [g_path, h_path] = paths.as_slice() else {
            return ctx.emit_error(&bad_compose_paths());
        };
        return run_compose([model_path, g_path, h_path], max_candidates, ctx);
    }
    let Some(parsed) = Direction::parse(direction) else {
        return ctx.emit_error(&unknown_direction(direction));
    };
    run_reindex(model_path, parsed, ctx)
}

/// The single-direction migration: load, execute the direction's
/// verdict, weaken, and render. `None` verdict = the no-schema-map
/// refusal.
fn run_reindex(
    model_path: &str,
    parsed: Direction,
    ctx: &mut Ctx<'_, impl Write, impl Write>,
) -> i32 {
    let model = match load_model(model_path) {
        Ok(model) => model,
        Err(labeled) => return ctx.emit_error(&labeled),
    };
    let Some(mut outcome) = parsed.verdict(&model) else {
        return ctx.emit_error(&no_schema_map(model_path));
    };
    weaken_constraints(&model, &mut outcome);
    emit_outcome(
        ctx,
        render::render_migrate(&outcome, &model.schema),
        |warnings| render::migrate_envelope(&outcome, warnings),
    );
    migration_exit(&outcome.lost)
}

/// The composition-law run (catherine-aci): load the three documents,
/// refuse a mapless one as its labeled error, refuse maps that do not
/// meet as a labeled mismatch, and render the verdict. A violation is
/// exit 3 (the finding class naming a row and both values); agree and
/// unknown are exit 0 — a completed bounded run, never a silent pass.
fn run_compose(
    paths: [&str; 3],
    max_candidates: usize,
    ctx: &mut Ctx<'_, impl Write, impl Write>,
) -> i32 {
    let first = match compose_document(paths[0], ctx) {
        Ok(model) => model,
        Err(code) => return code,
    };
    let second = match compose_document(paths[1], ctx) {
        Ok(model) => model,
        Err(code) => return code,
    };
    let composite = match compose_document(paths[2], ctx) {
        Ok(model) => model,
        Err(code) => return code,
    };
    let outcome = match migrate::compose(&first, &second, &composite, max_candidates) {
        Ok(outcome) => outcome,
        Err(mismatch) => return ctx.emit_error(&schema_mismatch(&mismatch)),
    };
    emit_outcome(ctx, render::render_compose(&outcome), |_| {
        render::compose_envelope(&outcome)
    });
    compose_exit(&outcome)
}

/// Load one `--compose` document: a read/parse failure is its labeled
/// error, and a document without a `schema_map` is the `no_schema_map`
/// refusal (the fail-open-seam rule). `Err` carries the decided exit.
fn compose_document(path: &str, ctx: &mut Ctx<'_, impl Write, impl Write>) -> Result<Model, i32> {
    let model = match load_model(path) {
        Ok(model) => model,
        Err(labeled) => return Err(ctx.emit_error(&labeled)),
    };
    if model.schema_map.is_none() {
        return Err(ctx.emit_error(&no_schema_map(path)));
    }
    Ok(model)
}

/// The migration tail's one render path: run-level warnings to stderr in
/// human mode, the machine envelope under `--json`, the human lines
/// otherwise (quiet suppresses them only). The envelope is built lazily
/// so the warnings channel is consumed exactly where the human run does.
fn emit_outcome<D: serde::Serialize, F>(
    ctx: &mut Ctx<'_, impl Write, impl Write>,
    human_lines: Vec<String>,
    envelope: F,
) where
    F: FnOnce(Vec<genesis::envelope::Warning>) -> genesis::envelope::Envelope<D>,
{
    ctx.print_warnings();
    if ctx.json {
        let warnings = ctx.take_warnings();
        let envelope = envelope(warnings);
        write_envelope(&envelope, ctx.stdout, ctx.stderr, "migrate");
    } else if !ctx.quiet {
        for line in human_lines {
            let _ = writeln!(ctx.stdout, "{line}");
        }
    }
}

/// The composition-law exit decision: the violation is the finding
/// class naming a row and both composed values (3); agree and unknown
/// are completed bounded runs (0) — unknown is never re-reported as
/// clean.
fn compose_exit(outcome: &migrate::ComposeOutcome) -> i32 {
    match outcome {
        // The table's violation numeral: a violation is the
        // highest-severity class, naming the row and both values.
        migrate::ComposeOutcome::Violation(_) => 3,
        migrate::ComposeOutcome::Agree | migrate::ComposeOutcome::Unknown { .. } => 0,
    }
}

/// `--compose` needs exactly two documents (the `g` map and the `h`
/// composite); any other count is a labeled usage error.
fn bad_compose_paths() -> LabeledError {
    LabeledError {
        code: "bad_argument".to_string(),
        line: None,
        column: None,
        message:
            "`--compose` takes exactly two documents: the `g` map and the declared composite `h`"
                .to_string(),
        hint: "use `--compose G_DOCUMENT H_DOCUMENT` after the model carrying `f`",
    }
}

/// The three maps do not meet, so the law cannot be checked: labeled,
/// never a guessed comparison.
fn schema_mismatch(mismatch: &migrate::ComposeSchemaMismatch) -> LabeledError {
    LabeledError {
        code: "compose_schema_mismatch".to_string(),
        line: None,
        column: None,
        message: format!(
            "the three maps do not meet: expected {}, found {} — the composition law needs `g` over `f`'s target and `h` over `f`'s source into `g`'s target",
            mismatch.expected, mismatch.found
        ),
        hint: "point `--compose` at the `g` document (its schema is f's target) and the `h` document (f's source schema, g's target schema)",
    }
}

/// The migration exit decision: lost data is a finding-bearing run —
/// the table's lost-data class; a lossless migration is clean. The
/// migration taxonomy has exactly one finding class, so the
/// min-over-class convention collapses to this presence test. The
/// constraint-level `weakened` findings ride the same class: a
/// weakened migration is a finding-bearing run, not a new exit.
fn migration_exit(lost: &[MigrationFinding]) -> i32 {
    if lost.is_empty() {
        0
    } else {
        LOST_DATA_EXIT_CODE
    }
}

/// The constraint-level signal (catherine-kpn.8, option (a)): run the
/// shared diff classifier (`schema_diff::dropped_constraints`) over the
/// document's accepted constraints translated through the declared map
/// into the embedded target schema, and append one `weakened` finding
/// per dropped constraint — the witness row names the constraint.
/// Rows and cells migrate exactly as [`migrate::reindex`] migrated
/// them; this only adds findings, re-sorted into the deterministic
/// order the kernel enumerates in.
fn weaken_constraints(model: &Model, outcome: &mut migrate::MigrationOutcome) {
    let Some(map) = &model.schema_map else {
        return;
    };
    let bound = weaken_bound(&model.instance, map);
    for dropped in schema_diff::dropped_constraints(&model.schema, &model.instance, map, &bound) {
        outcome.lost.push(MigrationFinding {
            label: EpistemicLabel::Executed,
            kind: MigrationFindingKind::Weakened {
                constraint: render::diff::spelled(&dropped.constraint, &model.schema.arrows),
                object: dropped.object,
                row: dropped.row,
            },
        });
    }
    outcome.lost.sort();
}

/// The scan's bound: the target vocabulary's objects, each with room
/// for the migrated data (the source rows its map preimage carries)
/// plus two separating rows — enough for the smallest witness of any
/// single-arrow-path constraint violation, never grown by the engine.
/// The candidate budget is the analysis default, the same one the
/// `diff` surface starts from.
fn weaken_bound(instance: &catherine_core::model::Instance, map: &SchemaMap) -> SearchBounds {
    let mut max_rows: BTreeMap<Ident, usize> = BTreeMap::new();
    for target_object in map.target.objects.keys() {
        let source_rows = map
            .objects
            .values()
            .filter_map(|image| image.as_ref())
            .filter(|image| *image == target_object)
            .map(|image| instance.rows.get(image).map(Vec::len).unwrap_or(0))
            .sum::<usize>();
        max_rows.insert(target_object.clone(), source_rows + 2);
    }
    SearchBounds {
        max_rows,
        max_candidates: ScopeCaps::default().max_candidates,
    }
}

/// catherine-alr: a document without a `schema_map` is not a migration —
/// labeled, never an empty success (the fail-open-seam rule).
fn no_schema_map(model_path: &str) -> LabeledError {
    LabeledError {
        code: "no_schema_map".to_string(),
        line: None,
        column: None,
        message: format!("`{model_path}` carries no `schema_map` — there is no migration to run"),
        hint: "add a total `schema_map` section (format_version 1.1), or use `catherine check` for plain model checking",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use catherine_core::findings::EpistemicLabel;
    use catherine_core::migrate::MigrationFindingKind;
    use catherine_core::model::{Ident, RowId};

    #[test]
    fn lossless_migration_is_clean() {
        assert_eq!(migration_exit(&[]), 0);
    }

    #[test]
    fn lost_data_is_a_finding_bearing_run() {
        let findings = vec![MigrationFinding {
            label: EpistemicLabel::Executed,
            kind: MigrationFindingKind::LostRow {
                object: Ident("Scratch".to_string()),
                row: RowId(0),
            },
        }];
        assert_eq!(migration_exit(&findings), LOST_DATA_EXIT_CODE);
    }
}

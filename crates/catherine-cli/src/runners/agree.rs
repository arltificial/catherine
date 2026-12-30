//! Purpose: the `agree` runner (beads epic `catherine-kw9`, ticket 7) —
//! compare two instances over their shared sub-schema and report every
//! cell-level disagreement.
//!
//! Responsibilities: load both documents with their presentation names,
//! run [`catherine_analysis::agree::agree`], render the disagreements
//! through the shared envelope/§5 stream discipline, and exit nonzero
//! when any disagreement exists. Unlike the `naturality` runner, no
//! schema refusal: schemas need only *share* a sub-schema, and the
//! check compares exactly the shared names.
//!
//! Rationale: no second pipeline — the loader, the envelope constructor,
//! and the warning channel are the check path's; only the operation and
//! payload differ (the analysis layer is serde-free, so the runner owns
//! the disagreements' JSON encoding, as the CLI owns every envelope).
//!
//! Anti-goal: agreement reports disagreements; it never merges or
//! rewrites either document.

use super::print_run_warnings;
use crate::composition::warn_duplicate_inputs;
use crate::dispatch::Ctx;
use crate::run::{load_model_with_rows, write_envelope};
use catherine_core::model::Ident;
use catherine_analysis::agree::{self, Absence, Disagreement, Side};
use catherine_analysis::obstructions::{self, Family, Obstruction};
use catherine_analysis::radius::{self, RadiusReport};
use genesis::envelope::{Envelope, EnvelopeKind, Warning};
use std::io::Write;

/// Run the agreement check. Partial overlap is the point — one-sided
/// rows are silence, mismatches are witnesses; a row the counterpart
/// names that a declared-complete set lacks is a witnessed absence
/// (openspec change `add-declared-completeness`). Any disagreement or
/// absence exits through the violation class (3).
pub fn run_agree(
    model_path: &str,
    second_path: &str,
    ctx: &mut Ctx<'_, impl Write, impl Write>,
) -> i32 {
    warn_duplicate_inputs(&[model_path, second_path], ctx);
    let (a, names_a) = match load_model_with_rows(model_path) {
        Ok(pair) => pair,
        Err(labeled) => return ctx.emit_error(&labeled),
    };
    let (b, names_b) = match load_model_with_rows(second_path) {
        Ok(pair) => pair,
        Err(labeled) => return ctx.emit_error(&labeled),
    };
    let disagreements = agree::agree(&a, &b, &names_a, &names_b);
    let absences = agree::absences(&a, &b, &names_a, &names_b);
    let measured = radius::radius(&a, &b, &names_a, &names_b);
    let families = obstructions::obstructions(&disagreements);
    let report = AgreementReport {
        disagreements: &disagreements,
        absences: &absences,
        measured: &measured,
        families: &families,
    };
    emit_agreement(&report, model_path, second_path, ctx)
}

/// The agree runner's witness lists plus its radius measurement, bundled
/// so the emit/envelope tail stays under the arity gate. The radius is a
/// measurement beside the witnesses — it never gates the exit code.
struct AgreementReport<'a> {
    disagreements: &'a [Disagreement],
    absences: &'a [Absence],
    measured: &'a RadiusReport,
    /// The failed-gluing families — a presentation over the
    /// disagreements, never an exit gate (beads `catherine-gfp`).
    families: &'a [Obstruction<'a>],
}

/// The emit/envelope tail of [`run_agree`]: the warning channel, the
/// `--json` envelope or the §5 human lines, and the exit decision —
/// any disagreement exits through the violation class (3).
fn emit_agreement(
    report: &AgreementReport<'_>,
    model_path: &str,
    second_path: &str,
    ctx: &mut Ctx<'_, impl Write, impl Write>,
) -> i32 {
    let clean = report.disagreements.is_empty() && report.absences.is_empty();
    print_run_warnings(ctx.json, &ctx.warnings, ctx.stderr);
    if ctx.json {
        let envelope = agree_envelope(report, ctx.take_warnings());
        write_envelope(&envelope, ctx.stdout, ctx.stderr, "agree");
    } else if !ctx.quiet {
        for line in render_disagreements(report.disagreements, model_path, second_path) {
            let _ = writeln!(ctx.stdout, "{line}");
        }
        for line in render_absences(report.absences, model_path, second_path) {
            let _ = writeln!(ctx.stdout, "{line}");
        }
        for line in render_obstructions(report.families) {
            let _ = writeln!(ctx.stdout, "{line}");
        }
        render_radius(report.measured, ctx.stdout);
    }
    if clean {
        0
    } else {
        3
    }
}

/// The `--json` branch's envelope: the check-kind success envelope over
/// the CLI-owned DTO.
fn agree_envelope<'a>(
    report: &'a AgreementReport<'a>,
    warnings: Vec<Warning>,
) -> Envelope<AgreeData<'a>> {
    Envelope::success(
        crate::render::CLI_VERSION,
        EnvelopeKind::Check,
        AgreeData {
            disagreements: report.disagreements.iter().map(Into::into).collect(),
            absences: report.absences.iter().map(Into::into).collect(),
            obstructions: report.families.iter().map(Into::into).collect(),
            consistency_radius: report.measured.value,
            radius_breakdown: report
                .measured
                .breakdown
                .iter()
                .map(Into::into)
                .collect(),
        },
        warnings,
        Vec::new(),
    )
}

/// The agree payload: `data.disagreements`, each disagreement encoded by
/// a CLI-owned DTO — the analysis layer stays serde-free, and the CLI
/// owns every envelope.
#[derive(Serialize)]
struct AgreeData<'a> {
    disagreements: Vec<DisagreementDto<'a>>,
    /// The failed-gluing families: always present — an empty conflict
    /// set renders an empty report, present, not an error (beads
    /// `catherine-gfp`).
    obstructions: Vec<ObstructionDto<'a>>,
    /// Present only when a declared-complete set is contradicted —
    /// without declarations the envelope is byte-identical to the
    /// pre-change output.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    absences: Vec<AbsenceDto<'a>>,
    /// The consistency radius measurement: the aggregate sup over
    /// compared cells, `null` when nothing was compared (beads
    /// `catherine-s3t`). A measurement, never an exit gate.
    consistency_radius: Option<f64>,
    /// Per-arrow field radii with distance > 0, sorted by arrow name.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    radius_breakdown: Vec<RadiusDto<'a>>,
}

/// The wire shape of one obstruction family: the shared object the
/// conflicts cluster on, the member count, the distinct arrows, and the
/// member witnesses in their natural order.
#[derive(Serialize)]
struct ObstructionDto<'a> {
    entity: &'a str,
    count: usize,
    arrows: Vec<&'a str>,
    members: Vec<DisagreementDto<'a>>,
}

impl<'a> From<&'a Obstruction<'a>> for ObstructionDto<'a> {
    fn from(family: &'a Obstruction<'a>) -> Self {
        ObstructionDto {
            entity: &family.entity.0,
            count: family.count,
            arrows: family
                .arrows
                .iter()
                .map(|arrow| arrow.0.as_str())
                .collect(),
            members: family
                .members
                .iter()
                .map(|witness| DisagreementDto::from(*witness))
                .collect(),
        }
    }
}

/// The wire shape of one field's radius.
#[derive(Serialize)]
struct RadiusDto<'a> {
    arrow: &'a str,
    radius: f64,
}

impl<'a> From<&'a (Ident, f64)> for RadiusDto<'a> {
    fn from(field: &'a (Ident, f64)) -> Self {
        RadiusDto {
            arrow: &field.0 .0,
            radius: field.1,
        }
    }
}

/// The wire shape of one absence: the declaring side spelled as the
/// document position it names.
#[derive(Serialize)]
struct AbsenceDto<'a> {
    entity: &'a str,
    key: &'a str,
    declaring_side: &'a str,
}

impl<'a> From<&'a Absence> for AbsenceDto<'a> {
    fn from(absence: &'a Absence) -> Self {
        AbsenceDto {
            entity: &absence.entity.0,
            key: &absence.key,
            declaring_side: match absence.declaring_side {
                Side::A => "a",
                Side::B => "b",
            },
        }
    }
}

/// The wire shape of one disagreement: the analysis witness's fields
/// verbatim (`entity`/`key`/`arrow` spelled, values as name or null).
#[derive(Serialize)]
struct DisagreementDto<'a> {
    entity: &'a str,
    key: &'a str,
    arrow: &'a str,
    value_a: Option<&'a str>,
    value_b: Option<&'a str>,
}

impl<'a> From<&'a Disagreement> for DisagreementDto<'a> {
    fn from(witness: &'a Disagreement) -> Self {
        DisagreementDto {
            entity: &witness.entity.0,
            key: &witness.key,
            arrow: &witness.arrow.0,
            value_a: witness.value_a.as_ref().map(|value| value.0.as_str()),
            value_b: witness.value_b.as_ref().map(|value| value.0.as_str()),
        }
    }
}

/// The §5 human lines: one line per disagreement, naming both documents.
fn render_disagreements(disagreements: &[Disagreement], a_path: &str, b_path: &str) -> Vec<String> {
    disagreements
        .iter()
        .map(|witness| {
            format!(
                "disagreement: {}.{} {} = {} (in {a_path}) ≠ {} (in {b_path})",
                witness.entity.0,
                witness.key,
                witness.arrow.0,
                value(witness.value_a.as_ref()),
                value(witness.value_b.as_ref()),
            )
        })
        .collect()
}

/// The §5 human lines for absences: one line per absence, naming the
/// declaring document and the counterpart that contradicts it.
fn render_absences(absences: &[Absence], a_path: &str, b_path: &str) -> Vec<String> {
    absences
        .iter()
        .map(|absence| {
            let (declaring, other) = match absence.declaring_side {
                Side::A => (a_path, b_path),
                Side::B => (b_path, a_path),
            };
            format!(
                "absence: {}.{} declared complete (in {declaring}) but named in {other}",
                absence.entity.0, absence.key,
            )
        })
        .collect()
}

/// The §5 obstruction lines: one per family, naming the shared object,
/// the member count, and the distinct arrows involved. Zero conflicts
/// render no lines — the empty report lives in the `--json` envelope.
/// Generic over the member type: the agree surface renders its
/// disagreement witnesses, the composition surface its anchored
/// findings (beads `catherine-gfp`, `catherine-svn`).
pub(crate) fn render_obstructions<T>(families: &[Family<'_, Ident, T>]) -> Vec<String> {
    families
        .iter()
        .map(|family| {
            let arrows = family
                .arrows
                .iter()
                .map(|arrow| arrow.0.as_str())
                .collect::<Vec<&str>>()
                .join(", ");
            let noun = if family.count == 1 {
                "witness"
            } else {
                "witnesses"
            };
            format!(
                "obstruction family {}: {n} {noun} across arrows {arrows}",
                family.entity.0,
                n = family.count,
            )
        })
        .collect()
}

/// The §5 radius line, when the measurement is defined — one line,
/// naming the argmax field when there is one.
fn render_radius(measured: &RadiusReport, stdout: &mut impl Write) {
    if let Some(value) = measured.value {
        let line = match &measured.max_field {
            Some(field) => format!("consistency radius: {value:.6} (max field: {})", field.0),
            None => format!("consistency radius: {value:.6}"),
        };
        let _ = writeln!(stdout, "{line}");
    }
}

/// A projected value's name, or `undefined` for a dangling cell.
fn value(value: Option<&Ident>) -> &str {
    value.map(|ident| ident.0.as_str()).unwrap_or("undefined")
}

use serde::Serialize;

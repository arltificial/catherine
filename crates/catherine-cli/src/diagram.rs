//! Purpose: the `diagram` runner (openspec change `add-diagram-surface`,
//! ticket catherine-1mi.7) — `catherine diagram <model.ct.json>
//! [--format dot|mermaid|edges]`, the read-only structure view over the
//! `diagram` capability's projection.
//!
//! Responsibilities: the pinned output-selection contract (Decision 5) —
//! `--format` selects [`render_dot`]/[`render_mermaid`]/[`render_edges`]
//! (default `dot`); `--json` emits the standard envelope carrying the
//! projection itself (never a rendered text view); `--format` combined
//! with `--json` and an unknown format value are labeled `bad_argument`
//! usage errors (exit 2); parse/build refusal keeps the shared labeled
//! error (exit 1) before any projection. The command never executes
//! checks: a completed render exits 0 on any parse-clean document.
//!
//! Rationale: no second pipeline — the shared loader ([`load_model`]),
//! the shared error emitters, the projection's committed pure
//! `project`, and the committed renderers. Human-by-default follows the
//! CLI contract (an explicit `--human` forces text; there is no TTY
//! flip), exactly like every other command.

use crate::args::bad_arg;
use crate::dispatch::Ctx;
use crate::pattern::emit_usage_error;
use crate::render::{payload, render_dot, render_edges, render_mermaid, LabeledError, CLI_VERSION};
use crate::run::{load_model, write_envelope};
use catherine_analysis::projection::{self, Projection};
use genesis::envelope::{Envelope, EnvelopeKind};
use std::io::Write;

mod command;

pub use command::command;

/// One diagram invocation's own flags; the output plumbing travels in
/// the run context.
pub(crate) struct DiagramRun<'a> {
    /// The model document to project and render.
    pub(crate) model_path: &'a str,
    /// The `--format` view selector; absent reads as `dot`.
    pub(crate) format: Option<&'a str>,
}

/// Project the document and render the selected view. Returns the
/// process exit code: 0 on any completed render, 1 on parse/build
/// refusal, 2 on usage error — never a finding exit, because the
/// command never executes checks.
pub(crate) fn run_diagram(run: DiagramRun<'_>, ctx: &mut Ctx<'_, impl Write, impl Write>) -> i32 {
    if let Err(labeled) = check_flags(run.format, ctx.json) {
        return emit_usage_error(&labeled, ctx);
    }
    let model = match load_model(run.model_path) {
        Ok(model) => model,
        Err(labeled) => return ctx.emit_error(&labeled),
    };
    emit(&projection::project(&model), run.format, ctx)
}

/// The CLI's own flag contract: `--format` names a known view and is
/// never combined with `--json` (the envelope carries the projection
/// itself, never a rendered text view).
fn check_flags(format: Option<&str>, json: bool) -> Result<(), LabeledError> {
    if format.is_some() && json {
        return Err(bad_arg(
            "--format and --json are mutually exclusive — the JSON envelope carries the projection itself, never a rendered text view".to_string(),
            "drop --format for the projection envelope, or drop --json and pick --format dot|mermaid|edges",
        ));
    }
    match format {
        None | Some("dot") | Some("mermaid") | Some("edges") => Ok(()),
        Some(other) => Err(bad_arg(
            format!("unknown --format `{other}` (expected dot, mermaid, or edges)"),
            "pick one of --format dot, --format mermaid, or --format edges",
        )),
    }
}

/// The completed render: the envelope under `--json`, the selected text
/// view otherwise. Exit 0 — a render is never a finding.
fn emit(p: &Projection, format: Option<&str>, ctx: &mut Ctx<'_, impl Write, impl Write>) -> i32 {
    ctx.print_warnings();
    if ctx.json {
        let warnings = ctx.take_warnings();
        let envelope = Envelope::success(
            CLI_VERSION,
            EnvelopeKind::Check,
            payload(p),
            warnings,
            Vec::new(),
        );
        write_envelope(&envelope, ctx.stdout, ctx.stderr, "diagram");
    } else if !ctx.quiet {
        let _ = writeln!(ctx.stdout, "{}", render_text(p, format));
    }
    0
}

/// The selected text view: `--format`'s value, `dot` by default.
fn render_text(p: &Projection, format: Option<&str>) -> String {
    match format {
        Some("mermaid") => render_mermaid(p),
        Some("edges") => render_edges(p),
        _ => render_dot(p),
    }
}

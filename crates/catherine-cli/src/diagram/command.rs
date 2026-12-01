//! Purpose: dispatch forwarding for `catherine diagram` (openspec
//! change `add-diagram-surface`, ticket catherine-1mi.7) — the wrapper
//! that hands the parsed command and the shared run context to
//! [`super::run_diagram`].
//!
//! Responsibilities: destructure [`crate::cli::Commands::Diagram`] and
//! call the runner with the context's settings, warnings, and streams.
//!
//! Rationale: the same command seam as the `pattern` wrapper, not a
//! second pipeline; the `unreachable!` arm documents that the
//! dispatcher routes only the `Diagram` variant here.

use crate::cli;
use crate::Ctx;
use std::io::Write;

/// Forward [`super::run_diagram`] on the shared execution path.
pub fn command<O: Write, E: Write>(command: &cli::Commands, ctx: &mut Ctx<'_, O, E>) -> i32 {
    let cli::Commands::Diagram { model, format } = command else {
        unreachable!("dispatch routes only Commands::Diagram here");
    };
    super::run_diagram(
        super::DiagramRun {
            model_path: model,
            format: format.as_deref(),
        },
        ctx,
    )
}

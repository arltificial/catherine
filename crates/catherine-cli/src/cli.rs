//! Purpose: the clap wiring — the `check`/`findings` subcommands over a
//! positional model path plus the one-subcommand-per-analysis-op set
//! (`search`, `redundant`, `underconstraint`, `distinguish`,
//! `naturality`, `query`), P7's `migrate`, and P8's `rules` (the rule
//! lens, plus the
//! `add-rules-projection` bridge's `--project`/`--columns`/`--action`
//! flags), the genesis guide's verbosity/format structs, and the
//! exit-code table the help text carries verbatim.
//!
//! Responsibilities: define [`Cli`] (genesis `CliVerbosity` + `CliFormat`
//! flattened, so `-v`/`-q` and `--json`/`--human` behave exactly as in
//! every suite tool) and [`Commands`] (`check`, `findings`, the
//! analysis commands, `migrate`, and `rules`; positional model paths);
//! publish
//! [`EXIT_CODE_TABLE`] — the adjudicated exit-code contract, its shipped
//! numerals unchanged — in the root and every subcommand's help, plus
//! [`LOST_DATA_EXIT_CODE`] for the one `add-delta-migration` class. The
//! projection help states its outside-the-hash/ledger boundary and the
//! product-declaration caveat, because a projection run is evidence about
//! a projection, never a sealed model claim.
//!
//! Rationale: genesis's `CliFormat` auto-detects JSON when stdout is not
//! a TTY, but the cli spec mandates human-by-default ("human-readable by
//! default, a genesis-vibes JSON envelope under `--json`") — an
//! auto-flip under a CI pipe would break the DESIGN §5 walkthrough's
//! human transcript. The caller therefore keys off the `json` flag
//! directly; the structs themselves stay the genesis-standard surface.
//! The analysis commands carry the same exit table: findings-bearing ops
//! (search-contradiction, redundant, underconstraint) exit through the
//! existing min-over-class-codes decision (5/6/7 — numerals stable once
//! shipped), while a search/distinguish run completing within its bounds
//! is a successful tool execution (exit 0) with the outcome in the
//! payload. `migrate` follows the same convention one class over: lost
//! data is a finding-bearing run (exit 8), a lossless migration is
//! clean (exit 0) — the loss report lives in the payload either way.

use clap::Parser;
use genesis::guide::{CliFormat, CliVerbosity};

/// The lost-data exit numeral (openspec change `add-delta-migration`):
/// the one class `migrate` can emit, and the table's lowest severity.
/// Migration findings are the kernel's `MigrationFinding` taxonomy, not
/// the check taxonomy — the numeral is defined beside the table so the
/// table, the help text, and the runner cannot drift apart.
pub const LOST_DATA_EXIT_CODE: i32 = 8;

/// The exit-code contract: `add-check-cli`'s adjudicated table, whose
/// numerals are stable once shipped, extended once by
/// `add-delta-migration` with the lost-data class (8) — an additive
/// numeral, every shipped code unchanged.
pub const EXIT_CODE_TABLE: &str = "\
exit codes:
  0  clean — zero findings
  1  parse/build failure — labeled error (parse error or typing violation), never a finding
  2  usage error — clap's own code for bad args/unknown subcommand; never a finding exit
  3  violation (highest severity)
  4  dangling
  5  contradiction
  6  underconstraint
  7  redundant
  8  lost data (lowest severity; migrate only)
multi-class runs exit with the minimum present class code.";

#[derive(Debug, Parser)]
#[command(
    name = env!("CARGO_BIN_NAME"),
    version = env!("CARGO_PKG_VERSION"),
    about = "Execute catherine model checks and print finding-typed diagnostics",
    after_help = EXIT_CODE_TABLE,
)]
pub struct Cli {
    /// Genesis-standard verbosity (-q / -v / -vv / -vvv).
    #[command(flatten)]
    pub verbose: CliVerbosity,

    /// Genesis-standard format flags (--json / --human).
    #[command(flatten)]
    pub format: CliFormat,

    #[command(subcommand)]
    pub command: Commands,
}

mod commands;

pub use commands::Commands;

/// The analysis scope-cap defaults, sourced from the analysis crate's
/// one configured place (task 12).
pub fn default_scope_caps() -> catherine_analysis::bounds::ScopeCaps {
    catherine_analysis::bounds::ScopeCaps::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The exit-code contract is pinned verbatim: shipped numerals are
    /// stable, and the one extension (lost data, 8) is additive — the
    /// analysis commands route findings-bearing results through the same
    /// numerals (5/6/7) and never drift the table.
    #[test]
    fn exit_code_table_is_pinned_verbatim() {
        assert_eq!(
            EXIT_CODE_TABLE,
            "\
exit codes:
  0  clean — zero findings
  1  parse/build failure — labeled error (parse error or typing violation), never a finding
  2  usage error — clap's own code for bad args/unknown subcommand; never a finding exit
  3  violation (highest severity)
  4  dangling
  5  contradiction
  6  underconstraint
  7  redundant
  8  lost data (lowest severity; migrate only)
multi-class runs exit with the minimum present class code."
        );
    }

    /// The lost-data numeral is the table's 8: the constant and the
    /// table are one contract, asserted together so neither can drift.
    #[test]
    fn lost_data_exit_matches_the_table_numeral() {
        assert_eq!(LOST_DATA_EXIT_CODE, 8);
        assert!(EXIT_CODE_TABLE.contains("8  lost data"));
    }
}

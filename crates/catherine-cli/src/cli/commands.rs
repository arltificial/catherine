//! Purpose: the [`Commands`] subcommand enum — one variant per surface
//! (`check`/`findings`, the analysis operations, `migrate`, `rules`, and
//! `pattern`), each positional model path(s) plus the flags its runner
//! reads, every help text carrying the shared exit-code table verbatim.
//!
//! Responsibilities: the clap surface only — parsing and validation (the
//! `required`/`conflicts_with` wiring), with the defaults sourced from
//! the analysis crate's [`default_scope_caps`]. The doc comments are the
//! adjudicated per-command contracts; they travel with the enum so the
//! help text and the runners cannot drift apart.
//!
//! Rationale: the enum's variant documentation dominates the cli module's
//! length, but every surface shares the same two non-variant items (the
//! `Cli` struct and the exit-code constants); the enum lives in a sibling
//! module so those stay readable, and the `cli::Commands` path the
//! dispatchers use is re-exported unchanged.

use super::{default_scope_caps, EXIT_CODE_TABLE};
use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Parse, build, and execute all checks; print every finding with
    /// its kind, epistemic label, and witness. Two or more documents are
    /// glued by declared name and checked jointly (the composition
    /// surface); one document is the unchanged single-document run.
    #[command(after_help = EXIT_CODE_TABLE)]
    Check {
        /// Paths to one or more .ct.json model documents.
        #[arg(required = true, num_args = 1.., value_name = "MODEL")]
        models: Vec<String>,
    },
    /// The findings-only view: same execution, same presentation, same
    /// exit contract — one execution path with `check`, never a re-run.
    /// Two or more documents run the joint (composition) check.
    #[command(after_help = EXIT_CODE_TABLE)]
    Findings {
        /// Paths to one or more .ct.json model documents.
        #[arg(required = true, num_args = 1.., value_name = "MODEL")]
        models: Vec<String>,
    },
    /// Bounded instance search: explicit bounds in, an honest outcome
    /// out — a witness instance, a contradiction finding (exhaustion
    /// completed within bounds), or UNKNOWN with the exact scope
    /// explored. Search/distinguish runs that complete within their
    /// bounds are successful tool executions (exit 0) with the outcome
    /// in the payload; an UNKNOWN payload names its epistemic state
    /// (`outcome: "unknown"` + the scope), which is not "clean".
    #[command(after_help = EXIT_CODE_TABLE)]
    Search {
        /// Path to the .ct.json model document.
        model: String,
        /// Per-object row counts of the searched shape, `object=count`
        /// (repeatable; an omitted object reads as 0 rows).
        #[arg(long = "rows", value_name = "OBJECT=COUNT")]
        rows: Vec<String>,
        /// Maximum candidates the engine may enumerate before the
        /// outcome is UNKNOWN with the explored scope.
        #[arg(long = "max-candidates", default_value_t = default_scope_caps().max_candidates)]
        max_candidates: usize,
    },
    /// Prove redundancy: every accepted equation whose two sides
    /// rewrite to the same normal form under the other accepted
    /// equations. Absent a proof, no redundancy claim is emitted. Each
    /// derivable declaration is reported, so an equation declared twice
    /// is named twice — the duplicate declaration, not a duplicated
    /// finding to collapse.
    #[command(after_help = EXIT_CODE_TABLE)]
    Redundant {
        /// Path to the .ct.json model document.
        model: String,
    },
    /// Raise the parallel-path domain question: paths with identical
    /// endpoints and no declared equation relating them, hypothesized —
    /// never a violation. Two or more documents are glued first, so a
    /// question that exists only at the seam is raised with source
    /// attribution naming the documents whose union created it.
    #[command(after_help = EXIT_CODE_TABLE)]
    Underconstraint {
        /// Paths to one or more .ct.json model documents.
        #[arg(required = true, num_args = 1.., value_name = "MODEL")]
        models: Vec<String>,
        /// Maximum path length to enumerate (a cyclic schema generates
        /// unboundedly many paths; the cap keeps the op total).
        #[arg(long = "max-path-length", default_value_t = default_scope_caps().max_path_length)]
        max_path_length: usize,
    },
    /// Bounded behavioral distinguishability of two instances over an
    /// explicit observation set — `distinguishable` naming the differing
    /// observation and both values, or `equivalent-in-scope`. The
    /// observation set is part of the result; no schema-equivalence
    /// claim is ever made. Completes within its bounds → exit 0.
    #[command(after_help = EXIT_CODE_TABLE)]
    Distinguish {
        /// Path to the first model document (its schema names the
        /// observation arrows).
        model: String,
        /// Path to the second model document.
        second: String,
        /// Observations, `path@object#row` with the path's arrows joined
        /// by `∘` and the row as its dense id — the transcripts'
        /// `Object#n` spelling (repeatable; at least one — the explicit
        /// observation set is the scope of the verdict).
        #[arg(long = "observe", value_name = "PATH@OBJECT#ROW", required = true)]
        observe: Vec<String>,
    },
    /// Naturality: execute the source document's declared `instance_map`
    /// against a target instance of the identical schema. For every arrow
    /// and every mapped source row, `map ∘ arrow` is compared with
    /// `arrow ∘ map`; a break is one `violation`/`executed` finding naming
    /// the arrow, the source row, and both composed values (exit 3).
    /// Identical schemas are required (the existing `schema_mismatch`
    /// refusal); a map cell naming a missing target row is a labeled
    /// `unknown_map_target` error before any finding. A source document
    /// without an `instance_map` warns and exits 0 — never a silent
    /// empty verification.
    #[command(after_help = EXIT_CODE_TABLE)]
    Naturality {
        /// Path to the source .ct.json model document (its
        /// `instance_map` is the claim being executed).
        model: String,
        /// Path to the target model document (same schema).
        second: String,
    },
    /// Agreement: compare two instance documents over their shared
    /// sub-schema. Rows are matched by presentation name per shared
    /// object; arrows are shared only when name, source, and target all
    /// match. Equal keys with equal projected values are silent — as is
    /// partial overlap (rows or keys present on only one side are NOT
    /// findings; agreement is not completeness). Every mismatch emits one
    /// disagreement witness naming entity, key, arrow, and both values
    /// (exit 3). Never merges or mutates either instance.
    #[command(after_help = EXIT_CODE_TABLE)]
    Agree {
        /// Path to the first .ct.json instance document.
        model: String,
        /// Path to the second .ct.json instance document.
        second: String,
    },
    /// Merge: glue two model documents along their shared sub-schema
    /// (kernel pushout). A clean or partial merge (one side lacks the
    /// shared entity) reports the merged model and exits 0. A shared
    /// identity conflict — the same arrow or object name declared with
    /// incompatible endpoints/types on both sides — is never silently
    /// placed: it yields one UNKNOWN-labeled merge cell whose witness
    /// names both conflicting declarations (exit 3). The tool never
    /// auto-resolves a conflict.
    #[command(after_help = EXIT_CODE_TABLE)]
    Merge {
        /// Path to the left .ct.json model document.
        left: String,
        /// Path to the right .ct.json model document.
        right: String,
    },
    /// Schema diff: classify a v1→v2 schema edit on the *enforced*
    /// constraints — cosmetic (presentation only: zero findings),
    /// accreted (constraints only added), weakened (a constraint is no
    /// longer enforced: one violation finding with a witness instance v2
    /// accepts and v1 rejects), equivalent-in-scope (no separating
    /// instance within the bounds), or unknown (the budget expired).
    /// Weakened exits through the finding-class table (3); every other
    /// completed classification exits 0 with the outcome in the payload.
    #[command(after_help = EXIT_CODE_TABLE)]
    Diff {
        /// Path to the first (old, v1) model document.
        model: String,
        /// Path to the second (new, v2) model document.
        second: String,
        /// Per-object row counts of the searched shape, `object=count`
        /// (repeatable; both schemas share the shape — an omitted object
        /// reads as 0 rows).
        #[arg(long = "rows", value_name = "OBJECT=COUNT")]
        rows: Vec<String>,
        /// Maximum candidates the scan may enumerate before the
        /// outcome is UNKNOWN with the explored scope.
        #[arg(long = "max-candidates", default_value_t = default_scope_caps().max_candidates)]
        max_candidates: usize,
    },
    /// Reachability over the typed instance: the closure from seeds
    /// along the named morphisms, forward or backward (the ported
    /// specodelic query primitive). Dangling values are never followed.
    #[command(after_help = EXIT_CODE_TABLE)]
    Query {
        /// Path to the .ct.json model document.
        model: String,
        /// Seeds, `object#row` with the row as its dense id (repeatable;
        /// at least one — unknown seeds are rejected, not ignored).
        #[arg(long = "seed", value_name = "OBJECT#ROW", required = true)]
        seed: Vec<String>,
        /// Morphisms to follow, by arrow name (repeatable; at least one).
        #[arg(long = "follow", value_name = "ARROW", required = true)]
        follow: Vec<String>,
        /// Which way the closure walks: forward (what seeds reach) or
        /// backward (what reaches them).
        #[arg(long = "direction", default_value = "forward")]
        direction: String,
    },
    /// Δ/Σ/Π migration: reindex the document's instance along its
    /// declared (total) schema map — the migrated instance summary, the
    /// row correspondence, and the loud lost-data enumeration (one
    /// finding per dropped row or valued dropped cell, labeled
    /// `executed`). A document without a `schema_map` is a labeled
    /// error, never an empty migration; lost data is a finding-bearing
    /// run (exit 8).
    ///
    /// `--direction sigma` runs the Σ pushforward (the union): the same
    /// transport, plus the union's two target-side findings —
    /// `undelivered_target_row` (a target row no source row delivers)
    /// and `duplicated_source_row` (one source row reaching several
    /// target rows, named once with all its targets).
    ///
    /// `--direction pi` runs the Π pushforward (the product): a product
    /// over an EMPTY fiber is the terminal element, so the run reports
    /// each invented default row — a target row whose fiber was empty,
    /// so the target carries a row no source row produced.
    /// Π does not report totality claims: "every X has a Y" is
    /// keys+dangling's job, not a product.
    ///
    /// `--compose G H` verifies the composition law instead of running
    /// one migration: with the model's map `f: A→B`, `G`'s map
    /// `g: B→C` and `H`'s declared composite `h: A→C`, migrating through
    /// `f` then `g` must equal migrating through `h`; the first
    /// disagreement is a violation naming the row and both composed
    /// values (exit 3). A budget that expires is `unknown` with the
    /// exact scope explored, never a clean pass.
    #[command(after_help = EXIT_CODE_TABLE)]
    Migrate {
        /// Path to the .ct.json model document carrying `schema_map`.
        model: String,
        /// Which pushforward to run: `delta` (the default reindex),
        /// `sigma` (the union), or `pi` (the product).
        #[arg(long, value_name = "DIRECTION", default_value = "delta")]
        direction: String,
        /// Verify the composition law over three maps instead of
        /// running one migration: the model's map is `f`, then the
        /// `g` document (its schema must be f's target) and the `h`
        /// document (the declared composite: f's source schema, g's
        /// target schema).
        #[arg(
            long = "compose",
            value_name = "G_DOCUMENT H_DOCUMENT",
            num_args = 2,
            conflicts_with = "direction"
        )]
        compose: Option<Vec<String>>,
        /// Maximum candidates the composition comparison may enumerate
        /// before the outcome is UNKNOWN with the explored scope
        /// (`--compose` only).
        #[arg(long = "max-candidates", default_value_t = default_scope_caps().max_candidates)]
        max_candidates: usize,
    },
    /// Rule lens: analyze the document's `rule_presentation` over the
    /// declared finite input domain — gap → underconstraint (6), overlap
    /// under `DeclaredDisjoint` → violation (3), shadow/derivable →
    /// redundant (7) — with each finding's Decision-1 taxonomy kind. A
    /// budget that expires is `outcome: "unknown"` with the exact scope
    /// (exit 0: a completed bounded run, never "clean"); a document
    /// without a `rule_presentation` is a labeled error.
    ///
    /// With `--project`, one rule per instance row of the named object is
    /// synthesized instead (predicate = the conjunction of the projected
    /// columns equal to their target row names, action = the row's own
    /// name or `--action`'s target, policy `DeclaredDisjoint`), and the
    /// input domain is the observed column tuples, optionally unioned
    /// with a `--values` product declaration. The projected claim is
    /// outside the model hash and the ledger — it is not sealed evidence:
    /// it reads *on this snapshot of rows, projected this way*. A product
    /// `--values` declaration can name combinations no row has: such an
    /// input is a genuine gap, and the gap reports the declared scope,
    /// not the data.
    #[command(after_help = EXIT_CODE_TABLE)]
    Rules {
        /// Path to the .ct.json model document carrying
        /// `rule_presentation`, or — with `--project` — the document
        /// whose instance rows are projected.
        model: String,
        /// Finite values per declared column, `column=v1,v2,...`
        /// (repeatable; every declared column needs one — the domain X
        /// is declared data, never inferred from instance rows). For a
        /// projection the declared product is unioned with the observed
        /// column tuples; an input no row covers is reported as a gap.
        #[arg(long = "values", value_name = "COLUMN=V1,V2,...")]
        values: Vec<String>,
        /// Maximum candidates the enumeration may materialize before
        /// the outcome is UNKNOWN with the explored scope.
        #[arg(long = "max-candidates", default_value_t = default_scope_caps().max_candidates)]
        max_candidates: usize,
        /// Project the named object's instance rows onto a rule table
        /// instead of reading the document's `rule_presentation` (the two
        /// are refused together). The claim is not part of the model hash
        /// or the ledger.
        #[arg(long = "project", value_name = "OBJECT")]
        project: Option<String>,
        /// Projected columns: arrows sourced at the `--project` object,
        /// comma-separated (each becomes a string-equality predicate on
        /// the arrow's target row name).
        #[arg(long = "columns", value_name = "ARROW,...")]
        columns: Option<String>,
        /// The projected action arrow (default: each row's own name).
        #[arg(long = "action", value_name = "ARROW")]
        action: Option<String>,
    },
    /// Read-only structure view: parse and build the document, derive
    /// the `diagram` capability's projection (rails with row counts,
    /// wires, the island partition, absence annotations, the equation
    /// legend), and render one text view — never execute checks, emit
    /// findings, or mutate state: a render is never a finding, and a
    /// completed render exits 0 regardless of what `check` would
    /// report. `--json` emits the envelope carrying the projection
    /// itself; `--format` combined with `--json` is a labeled usage
    /// error (exit 2).
    #[command(after_help = EXIT_CODE_TABLE)]
    Diagram {
        /// Path to the .ct.json model document.
        model: String,
        /// Which text view to render: `dot` (the default, the
        /// rendering source of truth), `mermaid`, or `edges` (the
        /// parseable projection rows).
        #[arg(long = "format", value_name = "FORMAT")]
        format: Option<String>,
    },
    /// Pattern lens: list the registered design-pattern lenses or run
    /// exactly one over the document. Findings reuse the existing
    /// taxonomy and exit at the minimum present class code; a bounded
    /// non-answer is `outcome: "unknown"` with its scope (exit 0, never
    /// "clean"); an omitted or unknown `--id` is a labeled `bad_argument`
    /// usage error (exit 2). `--list` prints id, name, abstraction, law
    /// kind, and scope, and runs no lens. A document without the surface
    /// the named lens evaluates reports UNKNOWN naming the missing
    /// surface; a parse/build failure keeps the shared labeled error.
    #[command(after_help = EXIT_CODE_TABLE)]
    Pattern {
        /// Path to the .ct.json model document (not read by `--list`).
        model: String,
        /// Run exactly this registered pattern lens (exact kebab-case id).
        #[arg(long = "id", value_name = "PATTERN")]
        id: Option<String>,
        /// Finite values per declared column, `column=v1,v2,...`
        /// (repeatable) — binds a rule-table lens's declared domain. The
        /// CLI checks the spelling; a declaration the lens cannot bind is
        /// the lens's labeled UNKNOWN naming the mismatch.
        #[arg(long = "values", value_name = "COLUMN=V1,V2,...")]
        values: Vec<String>,
        /// List the registered lenses and their law scope; runs no lens.
        #[arg(long = "list")]
        list: bool,
    },
}

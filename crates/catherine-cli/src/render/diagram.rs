//! Purpose: the four pure diagram views (add-diagram-surface tasks
//! 3.1–3.2) — Graphviz DOT, Mermaid, the TSV edges view, and the JSON
//! payload — over a [`Projection`] from `catherine-analysis`.
//!
//! Responsibilities: render the projection's declared facts only —
//! rails, wires, legend, and annotated absences — each view pure
//! (`&Projection -> String`/`Value`), deterministic, and never cleaner
//! than the artifact (Decision 3): empty-armed rails are marked,
//! absences ride along as note nodes/rows, and an empty wiring emits
//! the labeled `no_wiring` marker instead of vanishing. The legend is
//! presentation, never fused into the diagram: DOT/`%%` comment lines
//! after the body, TSV rows, payload fields. Multiplicity dedups in the
//! views (Decision 7): DOT/Mermaid bodies go through a
//! `BTreeSet<String>` (sorted dedup, byte-stable output); the edges
//! view keeps the projection's derived order.
//!
//! Rationale: DOT labels are quoted strings escaped with entities plus
//! `\"`; Mermaid identifiers are mangled by rail index (`o0`, `o1`,
//! …) so an object named `end` or `graph` can never start a diagram
//! line, and label text is entity-escaped so it cannot break out of the
//! `["..."]` span. The payload is the projection's existing serde
//! encoding — no second JSON convention.

use catherine_analysis::projection::{Annotation, LegendRow, Projection, Rail, Wire};
use std::collections::BTreeSet;

/// Escape label text for both views: the specodelic entity set, a
/// flattened newline, and (DOT only, via [`dot_escape`]) the quote.
fn mermaid_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('#', "&#35;")
        .replace('%', "&#37;")
        .replace('\n', " ")
}

/// The Mermaid entity escapes plus quote escaping: a label can never
/// break out of its quoted DOT span.
fn dot_escape(text: &str) -> String {
    mermaid_escape(text).replace('"', "\\\"")
}

/// Flatten a text cell for the TSV view: tabs and newlines become
/// spaces so every record stays one tab-separated line.
fn cell(text: &str) -> String {
    text.replace(['\n', '\t'], " ")
}

/// The Graphviz DOT view: sorted, deduplicated body under the fixed
/// header, the legend as `// legend:` comments after the closing brace.
pub fn render_dot(p: &Projection) -> String {
    let mut body: BTreeSet<String> = p.rails.iter().map(rail_dot_line).collect();
    body.extend(p.wires.iter().map(wire_dot_line));
    body.extend(
        p.annotations
            .iter()
            .enumerate()
            .map(|(i, a)| note_dot_line(i, a)),
    );
    let lines: String = body.iter().map(|l| format!("  {l}\n")).collect();
    format!(
        "digraph diagram {{\n  rankdir=LR;\n  node [shape=ellipse];\n{lines}}}\n{legend}",
        legend = dot_legend(p.legend.as_slice())
    )
}

/// One DOT rail node; an armed (empty-and-armed) rail is additionally
/// red-dashed so the absence stays visible.
fn rail_dot_line(rail: &Rail) -> String {
    let style = if rail.armed {
        ", style=dashed, color=red"
    } else {
        ""
    };
    format!(
        "\"{o}\" [label=\"{o} ({r})\"{s}];",
        o = dot_escape(&rail.object),
        r = rail.rows,
        s = style
    )
}

/// One DOT wire edge, arrow name as the edge label.
fn wire_dot_line(w: &Wire) -> String {
    format!(
        "\"{f}\" -> \"{t}\" [label=\"{a}\"];",
        f = dot_escape(&w.from),
        t = dot_escape(&w.to),
        a = dot_escape(&w.arrow)
    )
}

/// One red-dashed note node per absence annotation, labeled
/// `<kind>: <detail>` — the view's marked-empty guarantees.
fn note_dot_line(i: usize, a: &Annotation) -> String {
    let (kind, detail) = absence_parts(a);
    format!(
        "note_{i} [shape=box, color=red, style=dashed, label=\"{k}: {d}\"];",
        i = i,
        k = kind,
        d = dot_escape(&detail)
    )
}

/// The legend as DOT comment lines after the graph body: presentation
/// of declared text, never drawn as diagram elements.
fn dot_legend(legend: &[LegendRow]) -> String {
    legend
        .iter()
        .map(|row| format!("// legend: {}\n", cell(&row.equation)))
        .collect()
}

/// The Mermaid view: `flowchart LR` with rail-indexed node ids (`o0`,
/// `o1`, …) so no object name can start a diagram line; a sorted,
/// deduplicated body; the legend as `%% legend:` comments last.
pub fn render_mermaid(p: &Projection) -> String {
    let mut body: BTreeSet<String> = p
        .rails
        .iter()
        .enumerate()
        .map(|(i, r)| format!("o{i}[\"{}\"];", mermaid_escape(&r.object)))
        .collect();
    body.extend(wire_mermaid_lines(p));
    body.extend(
        (0..)
            .zip(&p.annotations)
            .map(|(i, a)| note_mermaid_line(i, a)),
    );
    let lines: String = body.iter().map(|l| format!("  {l}\n")).collect();
    let legend: String = p
        .legend
        .iter()
        .map(|row| format!("%% legend: {}\n", cell(&row.equation)))
        .collect();
    format!("flowchart LR\n{lines}{legend}")
}

/// The Mermaid wire edges, endpoints resolved to their rail index ids.
fn wire_mermaid_lines(p: &Projection) -> Vec<String> {
    p.wires
        .iter()
        .filter_map(|w| {
            let from = rail_id(&p.rails, &w.from)?;
            let to = rail_id(&p.rails, &w.to)?;
            Some(format!(
                "{from} -->|{a}| {to};",
                a = mermaid_escape(&w.arrow)
            ))
        })
        .collect()
}

/// One Mermaid note node per absence annotation.
fn note_mermaid_line(i: usize, a: &Annotation) -> String {
    let (k, d) = absence_parts(a);
    format!("n{i}[\"{k}: {d}\"];", i = i, k = k, d = mermaid_escape(&d))
}

/// The rail-index node id for an object name; a wire naming an object
/// with no rail names nothing (the projection's own contract).
fn rail_id(rails: &[Rail], object: &str) -> Option<String> {
    rails
        .iter()
        .enumerate()
        .find(|(_, r)| r.object == object)
        .map(|(i, _)| format!("o{i}"))
}

/// The TSV edges view in derived order — rails, wires (or the labeled
/// `no_wiring` marker), legend rows, absence rows — one record per
/// line, text cells flattened.
pub fn render_edges(p: &Projection) -> String {
    let rails = p.rails.iter().map(|r| {
        format!(
            "rail\t{o}\t{rows}\t{armed}",
            o = cell(&r.object),
            rows = r.rows,
            armed = r.armed
        )
    });
    let wires = wire_rows(&p.wires);
    let legend = p.legend.iter().map(legend_row);
    let absences = p
        .annotations
        .iter()
        .map(|a| absence_parts(a))
        .map(|(k, d)| format!("absence\t{k}\t{d}", d = cell(&d)));
    let lines: Vec<String> = rails.chain(wires).chain(legend).chain(absences).collect();
    format!("{}\n", lines.join("\n"))
}

/// The wire records, or the labeled empty-case marker: an empty wiring
/// is declared absent, never silently clean.
fn wire_rows(wires: &[Wire]) -> Vec<String> {
    if wires.is_empty() {
        return vec!["wire\t\tno_wiring\t\tdeclared arrows are absent".into()];
    }
    wires
        .iter()
        .map(|w| {
            format!(
                "wire\t{f}\t{a}\t{t}",
                f = cell(&w.from),
                a = cell(&w.arrow),
                t = cell(&w.to)
            )
        })
        .collect()
}

/// One legend record: the equation, then both paths joined with `∘`.
fn legend_row(row: &LegendRow) -> String {
    format!(
        "legend\t{e}\t{l}\t{r}",
        e = cell(&row.equation),
        l = joined(&row.lhs),
        r = joined(&row.rhs)
    )
}

/// A path as its arrow names joined with the composition mark.
fn joined(path: &[String]) -> String {
    cell(&path.join(" ∘ "))
}

/// The absence kind and detail for the note/row spellings.
fn absence_parts(a: &Annotation) -> (&'static str, String) {
    match a {
        Annotation::MissingWire { cluster, reason } => {
            ("MissingWire", format!("{cluster}: {reason}"))
        }
        Annotation::EmptyArmed { object } => ("EmptyArmed", object.clone()),
        Annotation::AllEmpty => ("AllEmpty", String::new()),
        Annotation::NoWiring => ("NoWiring", String::new()),
    }
}

/// The JSON payload: the projection's own serde encoding, unreshaped.
pub fn payload(p: &Projection) -> serde_json::Value {
    serde_json::to_value(p).unwrap_or(serde_json::Value::Null)
}

#[cfg(test)]
mod tests;

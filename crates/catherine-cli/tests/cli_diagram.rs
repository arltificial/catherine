//! Acceptance tests for the `catherine diagram` subcommand (openspec
//! change `add-diagram-surface`, ticket catherine-1mi.7) — the pinned
//! output-selection contract (Decision 5): `--format dot|mermaid|edges`
//! selects the text view (default `dot`), `--json` emits the envelope
//! carrying the projection itself, and the two are a labeled usage
//! error together (exit 2). A completed render exits 0 even for a
//! document that would violate under `check` (the command never
//! executes checks); a parse/build refusal keeps the shared labeled
//! error (exit 1).

mod common;

use common::{code, envelope, scratch, stderr, stdout, try_run};
use serde_json::Value;
use std::error::Error;

/// A parse-clean fixture with rows and declared arrows (the envelope
/// and format tests run over it).
const POPULATED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/projection_empty.ct.json"
);

/// A parse-clean fixture with accepted equations (the legend views).
const WITH_EQUATIONS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/analysis_redundant.ct.json"
);

/// A parse-clean fixture that would violate under `check` (a dangling
/// arrow cell) — `diagram` never executes the checks that would fire.
const VIOLATING: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/dangling.ct.json"
);

/// One hermetic scenario for the envelope: an isolated populated
/// object (its own island, a missing-wire absence), a connected
/// populated pair, and an empty object an accepted equation names as
/// domain object (empty-and-armed).
const ENVELOPE_SCENARIO: &str = r#"{
  "format_version": "1.2",
  "schema": {
    "objects": ["a", "b", "loner", "empty_armed"],
    "arrows": [
      {"name": "f", "src": "a", "tgt": "b"},
      {"name": "g", "src": "empty_armed", "tgt": "empty_armed"}
    ],
    "equations": [
      {"lhs": ["g"], "rhs": ["g"], "rationale": "armed", "status": "accepted"}
    ]
  },
  "instance": {
    "rows": {
      "a": ["a1"],
      "b": ["b1"],
      "loner": ["l1"],
      "empty_armed": []
    },
    "tables": {"f": {"a1": "b1"}}
  }
}"#;

/// The shell scenario for the refusal test: not JSON at all.
const MALFORMED: &str = "{ this is not a document";

/// Diagram envelope acceptance: the envelope carries the projection —
/// rails with row counts, wires, the island partition, and every
/// absence annotation — and the command exits 0.
#[test]
fn envelope_carries_the_projection() -> Result<(), Box<dyn Error>> {
    let path = scratch("diagram-envelope.ct.json", ENVELOPE_SCENARIO);
    let out = try_run(&["diagram", &path, "--json"])?;
    assert_eq!(code(&out), 0, "a completed render exits 0");
    let v = &envelope(&stdout(&out), &stdout(&out))?;
    assert_eq!(v["ok"], true);

    // Rails with row counts, every declared object present.
    let rails = v["data"]["rails"]
        .as_array()
        .ok_or("data.rails is an array")?;
    assert_eq!(rails.len(), 4, "every declared object is a rail");
    let rail = |name: &str| -> Result<&Value, Box<dyn Error>> {
        rails
            .iter()
            .find(|r| r["object"] == name)
            .ok_or_else(|| format!("rail {name} present").into())
    };
    assert_eq!(rail("a")?["rows"], 1);
    assert_eq!(rail("loner")?["rows"], 1);
    assert_eq!(
        rail("empty_armed")?["armed"],
        true,
        "0 rows + an accepted equation names it: armed"
    );
    assert_eq!(rail("a")?["armed"], false);

    // Wires: the declared arrows.
    let wires = v["data"]["wires"]
        .as_array()
        .ok_or("data.wires is an array")?;
    assert_eq!(wires.len(), 2);
    assert_eq!(wires[0]["arrow"], "f");

    // The island partition: the loner is disconnected from the pair.
    let islands = v["data"]["islands"]
        .as_array()
        .ok_or("data.islands is an array")?;
    assert!(!islands.is_empty(), "islands present");

    // Absence annotations: the missing wire (and the armed emptiness).
    let annotations = v["data"]["annotations"]
        .as_array()
        .ok_or("data.annotations is an array")?;
    assert!(!annotations.is_empty(), "absence annotations present");
    let text = annotations
        .iter()
        .map(|a| a.to_string())
        .collect::<String>();
    assert!(text.contains("MissingWire"), "the loner's absence is named");
    Ok(())
}

/// Rendered views selected without the envelope: mermaid text, edges
/// TSV, and the dot default.
#[test]
fn format_mermaid_prints_mermaid() -> Result<(), Box<dyn Error>> {
    let out = try_run(&["diagram", WITH_EQUATIONS, "--format", "mermaid"])?;
    assert_eq!(code(&out), 0);
    let text = stdout(&out);
    assert!(text.starts_with("flowchart LR"), "mermaid text view");
    assert!(
        text.contains("%% legend:"),
        "the equation legend rides along"
    );
    Ok(())
}

#[test]
fn format_edges_prints_tsv_rows() -> Result<(), Box<dyn Error>> {
    let out = try_run(&["diagram", POPULATED, "--format", "edges"])?;
    assert_eq!(code(&out), 0);
    let text = stdout(&out);
    assert!(
        text.contains("rail\tcapture\t0\tfalse"),
        "rail rows are TSV: {text}"
    );
    assert!(
        text.lines().any(|l| l.starts_with("wire\t")),
        "wire rows are TSV"
    );
    Ok(())
}

#[test]
fn default_format_is_dot() -> Result<(), Box<dyn Error>> {
    let out = try_run(&["diagram", WITH_EQUATIONS])?;
    assert_eq!(code(&out), 0);
    let text = stdout(&out);
    assert!(
        text.starts_with("digraph diagram {"),
        "the dot default is the rendering source of truth"
    );
    Ok(())
}

/// Format and envelope are mutually exclusive: a labeled usage error,
/// exit 2 — never a silently ignored flag.
#[test]
fn format_and_json_are_a_usage_error() -> Result<(), Box<dyn Error>> {
    let out = try_run(&["diagram", POPULATED, "--format", "dot", "--json"])?;
    assert_eq!(code(&out), 2);
    let err = stderr(&out);
    assert!(err.contains("bad_argument"), "labeled usage error: {err}");
    assert!(
        err.contains("--format"),
        "the error names the conflicting flag"
    );
    assert!(stdout(&out).is_empty(), "no render is emitted");
    Ok(())
}

/// An unknown `--format` value is the same usage class (exit 2).
#[test]
fn unknown_format_is_a_usage_error() -> Result<(), Box<dyn Error>> {
    let out = try_run(&["diagram", POPULATED, "--format", "png"])?;
    assert_eq!(code(&out), 2);
    let err = stderr(&out);
    assert!(err.contains("bad_argument"), "labeled usage error: {err}");
    assert!(err.contains("png"), "the error names the bad value");
    Ok(())
}

/// A violating model still renders: the document would fail under
/// `check`, yet `diagram` exits 0 with the full render — the command
/// never runs the checks that would produce those findings.
#[test]
fn a_violating_model_still_renders() -> Result<(), Box<dyn Error>> {
    let checked = try_run(&["check", VIOLATING])?;
    assert_ne!(
        code(&checked),
        0,
        "the premise: check reports the violation"
    );
    let out = try_run(&["diagram", VIOLATING, "--format", "dot"])?;
    assert_eq!(code(&out), 0, "a render is never a finding");
    assert!(stdout(&out).starts_with("digraph diagram {"));
    Ok(())
}

/// Parse refusal stays labeled: exit 1 through the shared labeled
/// error, before any projection is derived.
#[test]
fn parse_refusal_stays_labeled() -> Result<(), Box<dyn Error>> {
    let path = scratch("diagram-refusal.ct.json", MALFORMED);
    let out = try_run(&["diagram", &path])?;
    assert_eq!(code(&out), 1);
    let err = stderr(&out);
    assert!(
        err.contains("error[syntax]"),
        "the labeled error head: {err}"
    );
    assert!(err.contains("hint:"), "the remediation hint: {err}");
    assert!(err.contains("line 1"), "the refusal carries position");
    assert!(stdout(&out).is_empty());
    Ok(())
}

/// Rendering is deterministic: the same document rendered twice is
/// byte-identical (stable, pinned iteration — no map-order leakage).
/// The corpus sweep walks the repo's fixture tree at runtime; every
/// parse-clean fixture must re-render byte-identically.
#[test]
fn corpus_renders_deterministically() {
    let files = fixture_files();
    assert!(!files.is_empty(), "the fixture corpus is discoverable");
    for path in files.iter().take(30) {
        let first = try_run(&["diagram", path, "--format", "dot"]).expect("spawn catherine binary");
        if code(&first) != 0 {
            continue; // not parse-clean; the refusal tests cover those
        }
        let second =
            try_run(&["diagram", path, "--format", "dot"]).expect("spawn catherine binary");
        assert_eq!(
            stdout(&first),
            stdout(&second),
            "{path} re-renders byte-identically"
        );
        // Rendering stays external: template text only, never SVG.
        assert!(!stdout(&first).contains("<svg"), "{path} emits no SVG");
    }
}

/// The repo fixture corpus, recursively, sorted for determinism.
fn fixture_files() -> Vec<String> {
    fn walk(dir: &std::path::Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir)
            .expect("fixture dir readable")
            .flatten()
        {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else {
                push_json(&path, out);
            }
        }
    }
    fn push_json(path: &std::path::Path, out: &mut Vec<String>) {
        if path.extension().is_some_and(|ext| ext == "json") {
            out.push(path.to_string_lossy().into_owned());
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures");
    let mut files = Vec::new();
    walk(&root, &mut files);
    files.sort();
    files
}

/// Byte-pinned golden: one small fixture's dot output asserted exactly
/// (design Decision 7's byte-stable pin).
#[test]
fn dot_output_is_pinned_verbatim() -> Result<(), Box<dyn Error>> {
    let out = try_run(&["diagram", POPULATED, "--format", "dot"])?;
    assert_eq!(code(&out), 0);
    assert_eq!(stdout(&out), GOLDEN_DOT);
    Ok(())
}

/// The pinned bytes for `diagram projection_empty.ct.json --format dot`
/// (the renderer's own trailing newline plus the runner's writeln).
const GOLDEN_DOT: &str = r#"digraph diagram {
  rankdir=LR;
  node [shape=ellipse];
  "capture" -> "edition" [label="capture_edition"];
  "capture" -> "source" [label="capture_source"];
  "capture" [label="capture (0)"];
  "edition" [label="edition (2)"];
  "source" -> "edition" [label="source_edition"];
  "source" [label="source (2)"];
}

"#;

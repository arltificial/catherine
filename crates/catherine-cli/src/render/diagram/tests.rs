//! Purpose: the diagram renderers' escaping and determinism tests
//! (add-diagram-surface tasks 3.1–3.2).
//!
//! Responsibilities: pin the identifier-hazard and label-escape
//! guarantees (an object named `end`/`graph` never starts a diagram
//! line; `"`, `&`, `<`, `>`, `#`, `%`, and a newline never break out of
//! a quoted label), the byte-identical re-render, the derived-order
//! edges view, the no-fusion legend treatment, and the absence
//! annotations (note nodes in dot, absence rows in edges).

use super::{payload, render_dot, render_edges, render_mermaid};
use catherine_analysis::projection::{Annotation, Island, LegendRow, Projection, Rail, Wire};

/// A tiny in-test projection: two rails, one wire, one legend row, one
/// island, and two absence annotations.
fn fixture() -> Projection {
    Projection {
        rails: vec![
            Rail {
                object: "person".into(),
                rows: 2,
                armed: false,
            },
            Rail {
                object: "pet".into(),
                rows: 0,
                armed: true,
            },
        ],
        wires: vec![Wire {
            arrow: "owns".into(),
            from: "person".into(),
            to: "pet".into(),
        }],
        legend: vec![LegendRow {
            equation: "owns ∘ pet = id_person".into(),
            lhs: vec!["owns".into(), "pet".into()],
            rhs: vec!["id_person".into()],
        }],
        islands: vec![Island {
            objects: vec!["person".into(), "pet".into()],
        }],
        annotations: fixture_annotations(),
    }
}

/// The fixture's annotated absences: one of each kind the tests need.
fn fixture_annotations() -> Vec<Annotation> {
    vec![
        Annotation::EmptyArmed {
            object: "pet".into(),
        },
        Annotation::MissingWire {
            cluster: "lonely".into(),
            reason: "no wire".into(),
        },
    ]
}

#[test]
fn dot_renders_deterministically() {
    let a = render_dot(&fixture());
    let b = render_dot(&fixture());
    assert_eq!(a, b);
    assert!(a.starts_with("digraph diagram {"));
    assert!(a.lines().any(|l| l == "}"));
    assert!(a.contains('"'));
    assert!(a.contains("// legend: owns ∘ pet = id_person"));
}

#[test]
fn dot_marks_empty_armed_rails_and_absences() {
    let dot = render_dot(&fixture());
    assert!(dot.contains(r#""pet" [label="pet (0)", style=dashed, color=red];"#));
    assert!(!dot.contains(r#""person" [label="person (2)", style=dashed"#));
    // Absence note nodes: red-dashed boxes labeled `<kind>: <detail>`.
    assert!(dot.contains(r#"shape=box, color=red, style=dashed"#));
    assert!(dot.contains(r#"label="EmptyArmed: pet""#));
    assert!(dot.contains(r#"label="MissingWire: lonely: no wire""#));
    // The wire edge, once.
    assert_eq!(dot.matches(r#" -> "#).count(), 1);
    assert!(dot.contains(r#""person" -> "pet" [label="owns"];"#));
}

#[test]
fn dot_legend_is_comment_never_fused() {
    let dot = render_dot(&fixture());
    for line in dot.lines() {
        if line.contains("owns ∘ pet") {
            assert!(
                line.trim_start().starts_with("//"),
                "legend line must be a comment: {line}"
            );
        }
    }
    // No equation spelled as an edge or node label.
    assert!(!dot.contains(r#"[label="owns ∘ pet = id_person"]"#));
}

/// One rail with a hostile label and the NoWiring marker.
fn hostile_rail(name: &str) -> Projection {
    Projection {
        rails: vec![Rail {
            object: name.into(),
            rows: 1,
            armed: false,
        }],
        wires: Vec::new(),
        legend: Vec::new(),
        islands: Vec::new(),
        annotations: vec![Annotation::NoWiring],
    }
}

#[test]
fn dot_escapes_hostile_labels() {
    let dot = render_dot(&hostile_rail("a\"b&c<d>e#f%g\nh"));
    // The label stays inside one quoted span: exactly one node line,
    // quotes balanced, no raw newline inside it, no raw `"` leak.
    let label_line = dot
        .lines()
        .find(|l| l.contains("\"a\\\""))
        .unwrap_or_default();
    assert!(label_line.contains("\"a\\\""), "escaped node line");
    assert!(label_line.trim_end().ends_with(';'));
    // Object appears twice per node (name and label) → two of each.
    assert_eq!(dot.matches("&amp;").count(), 2);
    assert_eq!(dot.matches("&lt;").count(), 2);
    assert_eq!(dot.matches("&gt;").count(), 2);
    assert_eq!(dot.matches("&#35;").count(), 2);
    assert_eq!(dot.matches("&#37;").count(), 2);
    assert!(!dot.lines().any(|l| l.contains("\n")));
    // The newline was flattened, not emitted raw.
    assert!(!dot.contains("g\nh"));
}

#[test]
fn dot_marks_missing_wiring() {
    let p = Projection {
        rails: vec![Rail {
            object: "a".into(),
            rows: 1,
            armed: false,
        }],
        wires: Vec::new(),
        legend: Vec::new(),
        islands: Vec::new(),
        annotations: vec![Annotation::NoWiring],
    };
    let dot = render_dot(&p);
    assert!(dot.contains("NoWiring"));
    assert!(dot.contains("shape=box, color=red, style=dashed"));
}

/// The identifier-hazard projection: rails literally named `end` and
/// `graph`, one wire between them.
fn identifier_hazard() -> Projection {
    Projection {
        rails: vec![
            Rail {
                object: "end".into(),
                rows: 1,
                armed: false,
            },
            Rail {
                object: "graph".into(),
                rows: 1,
                armed: false,
            },
        ],
        wires: vec![Wire {
            arrow: "relates".into(),
            from: "end".into(),
            to: "graph".into(),
        }],
        legend: Vec::new(),
        islands: Vec::new(),
        annotations: Vec::new(),
    }
}

#[test]
fn mermaid_mangles_hazard_object_names() {
    let m = render_mermaid(&identifier_hazard());
    assert!(m.starts_with("flowchart LR"));
    assert!(m.contains("o0[\"end\"]"));
    assert!(m.contains("o1[\"graph\"]"));
    assert!(m.contains("o0 -->|relates| o1"));
}

#[test]
fn mermaid_lines_never_start_with_keywords() {
    let m = render_mermaid(&identifier_hazard());
    for line in m.lines().skip(1) {
        let head = line.trim_start();
        // No line may start with the bare keywords `end` or `graph`
        // (the node ids are always mangled `o<N>`).
        assert!(
            !head.starts_with("end ") && !head.starts_with("graph "),
            "line must not start with bare keyword: {line}"
        );
    }
}

/// An all-empty projection whose one rail label needs every entity
/// escape, plus the `AllEmpty` absence annotation.
fn hostile_label() -> Projection {
    Projection {
        rails: vec![Rail {
            object: "x&<y>".into(),
            rows: 0,
            armed: false,
        }],
        wires: Vec::new(),
        legend: Vec::new(),
        islands: Vec::new(),
        annotations: vec![Annotation::AllEmpty],
    }
}

#[test]
fn mermaid_escapes_hostile_labels_and_stays_deterministic() {
    let a = render_mermaid(&hostile_label());
    let b = render_mermaid(&hostile_label());
    assert_eq!(a, b, "same projection renders byte-identically");
    assert!(a.contains("o0[\"x&amp;&lt;y&gt;\"]"));
    assert!(a.contains("AllEmpty"));
}

#[test]
fn mermaid_legend_comments_come_last() {
    let p = Projection {
        rails: vec![Rail {
            object: "a".into(),
            rows: 0,
            armed: false,
        }],
        wires: Vec::new(),
        legend: vec![LegendRow {
            equation: "f = g".into(),
            lhs: vec!["f".into()],
            rhs: vec!["g".into()],
        }],
        islands: Vec::new(),
        annotations: Vec::new(),
    };
    let m = render_mermaid(&p);
    assert!(m.contains("%% legend: f = g"));
    let legend_idx = m.find("%% legend:").expect("legend comment present");
    let body_last = m
        .lines()
        .rev()
        .find(|l| !l.trim_start().starts_with("%%"))
        .expect("body lines present");
    let body_idx = m.rfind(body_last).expect("body position found");
    assert!(legend_idx > body_idx, "legend comments must come last");
}

#[test]
fn mermaid_safe_text_byte_identical() {
    let p = Projection {
        rails: vec![Rail {
            object: "plain object-1".into(),
            rows: 3,
            armed: false,
        }],
        wires: Vec::new(),
        legend: Vec::new(),
        islands: Vec::new(),
        annotations: Vec::new(),
    };
    let m = render_mermaid(&p);
    assert!(m.contains("o0[\"plain object-1\"]"));
}

/// The derived-order projection: rails and wires deliberately not
/// sorted by name, legend and absences riding along.
fn derived_order() -> Projection {
    let mut p = fixture();
    // Declared order, deliberately not sorted by name.
    p.rails = vec![
        Rail {
            object: "zeta".into(),
            rows: 1,
            armed: false,
        },
        Rail {
            object: "alpha".into(),
            rows: 2,
            armed: true,
        },
    ];
    p.wires = vec![
        Wire {
            arrow: "b".into(),
            from: "alpha".into(),
            to: "zeta".into(),
        },
        Wire {
            arrow: "a".into(),
            from: "zeta".into(),
            to: "alpha".into(),
        },
    ];
    p
}

#[test]
fn edges_keep_declared_order() {
    let tsv = render_edges(&derived_order());
    let rows: Vec<&str> = tsv.lines().collect();
    assert_eq!(rows[0], "rail\tzeta\t1\tfalse");
    assert_eq!(rows[1], "rail\talpha\t2\ttrue");
    assert_eq!(rows[2], "wire\talpha\tb\tzeta");
    assert_eq!(rows[3], "wire\tzeta\ta\talpha");
}

#[test]
fn edges_legend_then_absences_last() {
    let tsv = render_edges(&derived_order());
    let rows: Vec<&str> = tsv.lines().collect();
    assert!(rows.iter().any(|r| r.starts_with("legend\t")));
    let legend_idx = rows
        .iter()
        .position(|r| r.starts_with("legend\t"))
        .unwrap_or_default();
    assert!(rows.iter().any(|r| r.starts_with("absence\t")));
    let absence_idx = rows
        .iter()
        .position(|r| r.starts_with("absence\t"))
        .unwrap_or_default();
    assert!(legend_idx > 3, "legend after wires");
    assert!(absence_idx > legend_idx, "absence rows last");
    assert!(rows.contains(&"absence\tEmptyArmed\tpet"));
}

#[test]
fn edges_empty_wires_marker_row() {
    let p = Projection {
        rails: vec![Rail {
            object: "a".into(),
            rows: 1,
            armed: false,
        }],
        wires: Vec::new(),
        legend: Vec::new(),
        islands: Vec::new(),
        annotations: Vec::new(),
    };
    let tsv = render_edges(&p);
    assert!(tsv.contains("wire\t\tno_wiring\t\tdeclared arrows are absent"));
}

#[test]
fn edges_legend_paths_joined_and_cells_escaped() {
    let p = Projection {
        rails: Vec::new(),
        wires: Vec::new(),
        legend: vec![LegendRow {
            equation: "eq".into(),
            lhs: vec!["f".into(), "g".into()],
            rhs: vec!["h".into()],
        }],
        islands: Vec::new(),
        annotations: Vec::new(),
    };
    let mut p2 = p.clone();
    p2.rails = vec![Rail {
        object: "we\tird\nname".into(),
        rows: 0,
        armed: false,
    }];
    let tsv = render_edges(&p);
    assert!(tsv.contains("legend\teq\tf ∘ g\th"));
    let tsv2 = render_edges(&p2);
    assert!(tsv2.contains("we ird name"), "tab and newline flattened");
    assert!(!tsv2.contains("we\tird"));
}

#[test]
fn payload_serializes_projection() {
    let v = payload(&fixture());
    assert_eq!(v["rails"][0]["object"], "person");
    assert_eq!(v["wires"][0]["arrow"], "owns");
    assert_eq!(v["legend"][0]["lhs"][0], "owns");
    assert_eq!(v["annotations"][0]["EmptyArmed"]["object"], "pet");
    // Round-trips through the existing Serialize, no reshaping.
    let direct: serde_json::Value = serde_json::to_value(fixture()).expect("fixture serializes");
    assert_eq!(v, direct);
}

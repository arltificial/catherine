//! The executed coproduct check: an accepted coproduct's violations pin
//! their witnesses (uncovered row, doubly covered pair), a dangling
//! injection cell is not double-reported as a coverage failure, and a
//! clean closed table is silent.

use catherine_core::findings::{DanglingWitness, EpistemicLabel, Finding, FindingKind};
use catherine_core::model::{Ident, RowId};

use super::{coproduct_finding, findings, ACCEPTED};

/// Scenarios "Rogue variant is a violation with a witness" and "Dual
/// coverage is a violation naming both injections": an accepted
/// coproduct's executed violation names the uncovered `C` row, with an
/// injection pair exactly when that row is doubly covered.
#[test]
fn executed_coproduct_violations_pin_their_witnesses() {
    /// One scenario: the accepted document fragment, the supplied values,
    /// and the pinned witness.
    type Scenario<'a> = ((&'a str, &'a str, &'a str, &'a str), &'a [&'a str], &'a str);
    let cases: [Scenario; 2] = [
        (
            (
                ACCEPTED,
                r#""C": ["c1", "c2", "c3"], "V1": ["v1"], "V2": ["v2"]"#,
                r#""v1": "c1""#,
                r#""v2": "c2""#,
            ),
            &[],
            "the uncovered `c3` row is the only failure",
        ),
        (
            (
                ACCEPTED,
                r#""C": ["c1", "c2", "c3"], "V1": ["v1", "v2"], "V2": ["w1", "w2"]"#,
                r#""v1": "c1", "v2": "c3""#,
                r#""w1": "c3", "w2": "c2""#,
            ),
            &["i1", "i2"],
            "the doubly covered `c3` row names both injections",
        ),
    ];
    for (drawn, injections, what) in cases {
        let findings = findings(drawn);
        assert_eq!(
            findings,
            vec![coproduct_finding((EpistemicLabel::Executed, 2), injections)],
            "{what}: an accepted coproduct executes its coverage check"
        );
        assert_eq!(findings.len(), 1, "{what}: exactly one executed violation");
        assert_eq!(
            findings[0].label,
            EpistemicLabel::Executed,
            "{what}: the violation is executed, not hypothesized"
        );
    }
}

/// Scenario "Dangling injection cells are not double-reported": an
/// unresolved cell in a declared injection already carries its dangling
/// finding, so the incomplete declaration emits no coverage failure.
#[test]
fn dangling_injection_cell_is_not_double_reported() {
    let findings = findings((
        ACCEPTED,
        r#""C": ["c1", "c2", "c3"], "V1": ["v1", "v2"], "V2": ["w1"]"#,
        r#""v1": "c1""#,
        r#""w1": "c2""#,
    ));
    assert_eq!(
        findings,
        vec![Finding {
            label: EpistemicLabel::Executed,
            kind: FindingKind::Dangling(DanglingWitness {
                arrow: Ident("i1".to_string()),
                src: RowId(1),
            }),
        }],
        "the dangling cell is reported once and never as a coverage failure"
    );
    assert_ne!(
        findings,
        Vec::<Finding>::new(),
        "the cell is still reported"
    );
    let nonempty = !findings.is_empty();
    assert!(nonempty, "the dangling cell is never silenced");
}

/// Scenario "Clean closed table is silent": every row is covered exactly
/// once, so the check emits nothing.
#[test]
fn clean_closed_table_is_silent() {
    let findings = findings((
        ACCEPTED,
        r#""C": ["c1", "c2"], "V1": ["v1"], "V2": ["w1"]"#,
        r#""v1": "c1""#,
        r#""w1": "c2""#,
    ));
    assert!(findings.is_empty(), "a clean closed table emits no finding");
}

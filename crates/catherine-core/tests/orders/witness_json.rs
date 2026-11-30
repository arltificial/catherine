//! The order witnesses' JSON encodings (additive 1.8): the extensiveness
//! witness names `cl`, the row, the lost predicate (its declared arrow
//! list), and both sides; the monotonicity witness names the pair and
//! both images. Pinned verbatim — the serialized shape is the promise
//! downstream printers and the wasm boundary consume.

use catherine_core::findings::{
    EpistemicLabel, Finding, FindingKind, OrderWitness, ViolationWitness,
};
use catherine_core::model::{Ident, RowId};
use serde_json::json;

#[test]
fn extensive_witness_serializes_its_sides_and_predicate() {
    let finding = Finding {
        label: EpistemicLabel::Executed,
        kind: FindingKind::Violation(ViolationWitness::Order(OrderWitness::Extensive {
            order: 0,
            closure: Ident("cl".to_string()),
            row: RowId(0),
            predicate: vec![Ident("p".to_string()), Ident("q".to_string())],
            image: RowId(1),
        })),
    };
    let encoded = serde_json::to_value(&finding).unwrap();
    assert_eq!(
        encoded,
        json!({
            "label": "executed",
            "kind": "violation",
            "witness": {
                "order": 0,
                "closure": "cl",
                "row": 0,
                "predicate": ["p", "q"],
                "image": 1,
            }
        }),
        "the extensiveness witness names the closure, the row, the lost predicate, and both sides"
    );
}

#[test]
fn monotone_witness_serializes_the_pair_and_both_images() {
    let finding = Finding {
        label: EpistemicLabel::Executed,
        kind: FindingKind::Violation(ViolationWitness::Order(OrderWitness::Monotone {
            order: 0,
            closure: Ident("cl".to_string()),
            rows: [RowId(0), RowId(2)],
            images: [RowId(1), RowId(3)],
        })),
    };
    let encoded = serde_json::to_value(&finding).unwrap();
    assert_eq!(
        encoded,
        json!({
            "label": "executed",
            "kind": "violation",
            "witness": {
                "order": 0,
                "closure": "cl",
                "rows": [0, 2],
                "images": [1, 3],
            }
        }),
        "the monotonicity witness names the pair and both images"
    );
}

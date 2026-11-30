//! The version gate of the rule-presentation section: the additive
//! minor knows 1.7's current family — a too-new minor is a labeled
//! rejection naming the known version.

use catherine_core::error::{ErrorCode, ParseError};
use catherine_core::parse::parse;

use super::{doc, insist_err, VALID};

#[test]
fn the_additive_minor_gate_knows_1_7() {
    let too_new = doc(VALID).replace(
        "\"format_version\": \"1.2\"",
        "\"format_version\": \"1.10\"",
    );
    let ParseError::Semantic(semantic) = insist_err(parse(&too_new), "1.10 is unknown") else {
        panic!("an unknown minor is a labeled rejection");
    };
    assert_eq!(semantic.code, ErrorCode::UnsupportedVersion);
    assert!(
        semantic.message.contains("known version is 1.9"),
        "the gate names the known version: {}",
        semantic.message
    );
}

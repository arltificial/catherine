//! Raw document shapes and the schema-side validation passes (version
//! gate, objects, arrows, equations). Split out of `parse.rs` verbatim
//! during the mechanical lint refactor; no behavior change.

use super::coproducts::RawCoproduct;
use super::instance_map::RawInstanceMap;
use super::keys::RawKey;
use super::pullbacks::RawPullback;
use super::rule_presentation::RawRulePresentation;
use super::schema_map::RawSchemaMap;
use super::spans::Spans;
use crate::error::ErrorCode;
use crate::model::{Arrow, ConstraintStatus, Ident, Version};
use serde::Deserialize;
use std::collections::BTreeMap;

/// The raw document as deserialized by serde_json: presentation strings,
/// no interpretation. Semantic validation runs against the span scan of
/// the same text, so every error can point at its node.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawDoc {
    #[serde(default)]
    pub(super) format_version: Option<String>,
    #[serde(default)]
    pub(super) schema: Option<RawSchema>,
    #[serde(default)]
    pub(super) instance: Option<RawInstance>,
    #[serde(default)]
    pub(super) schema_map: Option<RawSchemaMap>,
    #[serde(default)]
    pub(super) rule_presentation: Option<RawRulePresentation>,
    #[serde(default)]
    pub(super) instance_map: Option<RawInstanceMap>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawSchema {
    #[serde(default)]
    pub(super) objects: Vec<String>,
    #[serde(default)]
    pub(super) arrows: Vec<RawArrow>,
    #[serde(default)]
    pub(super) equations: Vec<RawEquation>,
    #[serde(default)]
    pub(super) keys: Vec<RawKey>,
    #[serde(default)]
    pub(super) coproducts: Vec<RawCoproduct>,
    #[serde(default)]
    pub(super) pullbacks: Vec<RawPullback>,
    /// Additive `schema.orders` (format 1.8, `add-declared-object-orders`):
    /// declared row orders — a predicate family per object plus the
    /// closure endomorphism whose extensiveness and monotonicity are
    /// executed over it. Absent in every earlier document (hash-neutral).
    #[serde(default)]
    pub(super) orders: Vec<super::orders::RawOrder>,
    /// Additive `schema.stored` (ticket `catherine-kw9.3`): declared
    /// arrow → storing column(s). Deliberately not version-gated: it is
    /// presentation metadata the CLI's granularity lint reads and
    /// changes no kernel semantics, so it parses under any known 1.x
    /// minor and is absent (hash-neutral) in every older document.
    #[serde(default)]
    pub(super) stored: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawArrow {
    pub(super) name: String,
    pub(super) src: String,
    pub(super) tgt: String,
}

/// One raw equation entry: cloned into a deferred resolution when its
/// paths may name a sibling document's arrows.
#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct RawEquation {
    pub(super) lhs: Vec<String>,
    pub(super) rhs: Vec<String>,
    #[serde(default)]
    pub(super) rationale: String,
    #[serde(default)]
    pub(super) status: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawInstance {
    #[serde(default)]
    pub(super) rows: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub(super) tables: BTreeMap<String, BTreeMap<String, Option<String>>>,
    /// Additive `instance.completeness` (format 1.10,
    /// `add-declared-completeness`): object names whose declared row
    /// sets are the complete set. Absent in every earlier document
    /// (hash-neutral).
    #[serde(default)]
    pub(super) completeness: Vec<String>,
    /// Additive `instance.scales` (format 1.11, `catherine-s3t`): per
    /// arrow, the divisor + value map that makes a numeric difference
    /// read as graded distance. Absent in every earlier document
    /// (hash-neutral).
    #[serde(default)]
    pub(super) scales: BTreeMap<String, RawArrowScale>,
}

/// One raw scale entry: the positive integer divisor and the
/// spellings mapped into numbers.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawArrowScale {
    #[serde(default)]
    pub(super) values: BTreeMap<String, f64>,
    pub(super) divisor: u64,
}

/// The highest additive minor this build's parser knows. Additive minors
/// above it must be rejected, not silently parsed: a future 1.x with
/// semantics this build doesn't understand must never be misinterpreted
/// (no-guessed-parse rule). Raise this when new additive semantics land.
/// 1 = the `schema_map` section (add-delta-migration phase A);
/// 2 = the `rule_presentation` section (add-rule-lens phase A);
/// 3 = the `schema.keys` section (add-declarative-keys; an absent or
/// empty list is hash-neutral);
/// 4 = the `instance_map` section (add-instance-morphism; absent or
/// empty is hash-neutral);
/// 5 = the `schema.coproducts` section (add-coproduct-exhaustiveness;
/// absent or empty is hash-neutral);
/// 6 = the `schema.pullbacks` section (add-pullback-checks; absent or
/// empty is hash-neutral);
/// 7 = identity equation paths (add-identity-arrows; an equation side may
/// be the empty path — the explicit identity; absent usage is
/// hash-neutral);
/// 8 = the `schema.orders` section (add-declared-object-orders; absent
/// or empty is hash-neutral);
/// 9 = the orders' `connection` field (add-declared-object-orders
/// tasks 3.1-3.2, the Galois connection; absent is hash-neutral);
/// 10 = the `instance.completeness` field (add-declared-completeness;
/// absent or empty is hash-neutral);
/// 11 = the `instance.scales` field (catherine-s3t consistency radius;
/// absent or empty is hash-neutral).
///
/// The single source of truth: the version gate, the error message, and
/// the CLI's remediation hint ([`KNOWN_VERSION_HINT`]) all derive from
/// this one literal.
macro_rules! known_version {
    ($minor:literal) => {
        pub const KNOWN_MINOR: u64 = $minor;
        /// The `unsupported_version` remediation hint, worded from the
        /// same cap: the CLI renders it verbatim, so the named version
        /// can never drift from [`KNOWN_MINOR`].
        pub const KNOWN_VERSION_HINT: &str = concat!(
            "set format_version to \"1.",
            stringify!($minor),
            "\" — the known version is 1.",
            stringify!($minor),
            "; raise KNOWN_MINOR when new additive semantics land"
        );
    };
}
known_version!(11);

/// The version gate: `MAJOR.MINOR`, present, well-formed, known major, minor within `KNOWN_MINOR`.
pub(super) fn check_version(
    doc: &RawDoc,
    spans: &Spans,
) -> Result<Version, crate::error::ParseError> {
    let Some(text) = &doc.format_version else {
        return Err(spans.semantic(
            "",
            ErrorCode::UnsupportedVersion,
            "missing `format_version`: expected `MAJOR.MINOR`".to_string(),
        ));
    };
    let Some((major, minor)) = parse_version(text) else {
        return Err(spans.semantic(
            "/format_version",
            ErrorCode::UnsupportedVersion,
            format!("malformed `format_version` `{text}`: expected `MAJOR.MINOR`"),
        ));
    };
    let found = Version { major, minor };
    known_version(spans, found, text)?;
    Ok(found)
}

/// The known-version gate: major 1 only, minor within [`KNOWN_MINOR`].
fn known_version(
    spans: &Spans,
    found: Version,
    text: &str,
) -> Result<(), crate::error::ParseError> {
    if found.major != 1 {
        return Err(spans.semantic(
            "/format_version",
            ErrorCode::UnsupportedVersion,
            format!("unsupported `format_version` `{text}`: known major is 1"),
        ));
    }
    if found.minor > KNOWN_MINOR {
        return Err(spans.semantic(
            "/format_version",
            ErrorCode::UnsupportedVersion,
            format!("unsupported `format_version` `{text}`: known version is 1.{KNOWN_MINOR}"),
        ));
    }
    Ok(())
}

/// Schema objects: ident charset and duplicate idents (second occurrence).
pub(super) fn check_objects(
    schema: &RawSchema,
    spans: &Spans,
) -> Result<BTreeMap<Ident, ()>, crate::error::ParseError> {
    let mut objects = BTreeMap::new();
    for (i, name) in schema.objects.iter().enumerate() {
        check_ident(spans, &format!("/schema/objects/{i}"), name)?;
        let ident = Ident(name.clone());
        if objects.contains_key(&ident) {
            return Err(spans.semantic(
                &format!("/schema/objects/{i}"),
                ErrorCode::DuplicateIdent,
                format!("duplicate object ident `{name}`"),
            ));
        }
        objects.insert(ident, ());
    }
    Ok(objects)
}

/// Schema arrows: name charset + duplicates; src/tgt charset and
/// declaredness.
pub(super) fn check_arrows(
    schema: &RawSchema,
    objects: &BTreeMap<Ident, ()>,
    spans: &Spans,
) -> Result<BTreeMap<Ident, Arrow>, crate::error::ParseError> {
    let mut arrows = BTreeMap::new();
    for (i, raw) in schema.arrows.iter().enumerate() {
        check_ident(spans, &format!("/schema/arrows/{i}/name"), &raw.name)?;
        let name = Ident(raw.name.clone());
        if arrows.contains_key(&name) {
            return Err(duplicate_arrow(&ArrowCheck { raw, index: i }, spans));
        }
        check_arrow_endpoints(&ArrowCheck { raw, index: i }, objects, spans)?;
        arrows.insert(
            name,
            Arrow {
                src: Ident(raw.src.clone()),
                tgt: Ident(raw.tgt.clone()),
            },
        );
    }
    Ok(arrows)
}

/// One raw arrow under validation: the entry and its `/schema/arrows/{i}`
/// pointer base, passed as one bundle.
struct ArrowCheck<'a> {
    raw: &'a RawArrow,
    index: usize,
}

/// The labeled rejection of a repeated arrow ident, at the repeat.
fn duplicate_arrow(arrow: &ArrowCheck, spans: &Spans) -> crate::error::ParseError {
    spans.semantic(
        &format!("/schema/arrows/{}/name", arrow.index),
        ErrorCode::DuplicateIdent,
        format!("duplicate arrow ident `{}`", arrow.raw.name),
    )
}

/// One arrow's endpoints: idents naming declared objects.
fn check_arrow_endpoints(
    arrow: &ArrowCheck,
    objects: &BTreeMap<Ident, ()>,
    spans: &Spans,
) -> Result<(), crate::error::ParseError> {
    let raw = arrow.raw;
    for (field, endpoint) in [("src", &raw.src), ("tgt", &raw.tgt)] {
        let node = format!("/schema/arrows/{}/{field}", arrow.index);
        check_ident(spans, &node, endpoint)?;
        if !objects.contains_key(&Ident(endpoint.clone())) {
            return Err(spans.syntax(
                &node,
                format!(
                    "arrow `{}`: {field} object `{endpoint}` is not declared",
                    raw.name
                ),
            ));
        }
    }
    Ok(())
}

/// The arrow table the equation checks report through: the declared
/// arrows and the span source, passed as one bundle.
pub(super) struct ArrowTable<'a> {
    pub(super) arrows: &'a BTreeMap<Ident, Arrow>,
    pub(super) spans: &'a Spans,
}

/// The inputs of one constraint-status check: the raw `status` field, the
/// constrained element's pointer base, the span source, and the element
/// kind named in the message. Shared by equations, keys, coproducts, and
/// pullbacks.
pub(super) struct StatusCheck<'a> {
    pub(super) status: Option<&'a str>,
    pub(super) base: &'a str,
    pub(super) spans: &'a Spans,
    pub(super) subject: &'a str,
}

/// Constraint status: absent defaults to `accepted`; anything but
/// `proposed`/`accepted` is rejected.
pub(super) fn check_status(
    check: &StatusCheck<'_>,
) -> Result<ConstraintStatus, crate::error::ParseError> {
    match check.status {
        None => Ok(ConstraintStatus::Accepted),
        Some("proposed") => Ok(ConstraintStatus::Proposed),
        Some("accepted") => Ok(ConstraintStatus::Accepted),
        Some(other) => Err(check.spans.semantic(
            &format!("{}/status", check.base),
            ErrorCode::InvalidStatus,
            format!(
                "invalid {} status `{other}`: must be `proposed` or `accepted`",
                check.subject
            ),
        )),
    }
}

/// Version spelling: `MAJOR.MINOR`, both all-digits, no sign or padding
/// rules beyond JSON string content.
fn parse_version(text: &str) -> Option<(u64, u64)> {
    let (major, minor) = text.split_once('.')?;
    if major.is_empty() || minor.is_empty() {
        return None;
    }
    if !major.bytes().all(|b| b.is_ascii_digit()) || !minor.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((major.parse().ok()?, minor.parse().ok()?))
}

/// Ident charset `[A-Za-z_][A-Za-z0-9_]*` (DESIGN §4.1).
pub(super) fn is_ident(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub(super) fn check_ident(
    spans: &Spans,
    node: &str,
    name: &str,
) -> Result<(), crate::error::ParseError> {
    if is_ident(name) {
        Ok(())
    } else {
        Err(spans.semantic(
            node,
            ErrorCode::InvalidIdent,
            format!("invalid ident `{name}`: must match [A-Za-z_][A-Za-z0-9_]*"),
        ))
    }
}

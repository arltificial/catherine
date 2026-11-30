//! The document's sections after the version gate: the required
//! `schema`/`instance` pair plus the three optional additive sections.
//! Split out of `mod.rs` verbatim (mechanical lint refactor); no
//! behavior change.

use super::schema::RawDoc;
use super::spans::Spans;
use crate::error::ParseError;

/// The required `schema`/`instance` pair plus the three optional additive
/// sections, in document order.
pub(super) type RawSections = (
    super::schema::RawSchema,
    super::schema::RawInstance,
    RawAdditives,
);

/// The optional additive sections, in document order.
pub(super) type RawAdditives = (
    Option<super::schema_map::RawSchemaMap>,
    Option<super::rule_presentation::RawRulePresentation>,
    Option<super::instance_map::RawInstanceMap>,
);

/// The document's sections after the version gate: the required
/// `schema`/`instance` pair (each rejected in document order — `schema`
/// first, then `instance`) plus the three optional additive sections.
pub(super) fn required_sections(doc: RawDoc, spans: &Spans) -> Result<RawSections, ParseError> {
    let RawDoc {
        schema,
        instance,
        schema_map,
        rule_presentation,
        instance_map,
        ..
    } = doc;
    let Some(schema) = schema else {
        return Err(spans.syntax("", "missing required field `schema`"));
    };
    let Some(instance) = instance else {
        return Err(spans.syntax("", "missing required field `instance`"));
    };
    Ok((
        schema,
        instance,
        (schema_map, rule_presentation, instance_map),
    ))
}

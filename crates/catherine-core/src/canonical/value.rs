//! The model as a canonical-shape JSON value. Split out of `canonical.rs`
//! verbatim (mechanical lint refactor); no behavior change.

use crate::model::{
    Coproduct, Equation, Ident, Key, Model, Order, Rule, RulePresentation, Schema, SchemaMap,
};
use serde_json::Value;
use std::collections::BTreeMap;

use super::instance::{instance_map_value, instance_value};
use super::predicate::predicate_value;
use super::pullbacks::pullback_values;
use super::writer::write_value;

/// Canonical serialization: a valid `.ct.json` v1 document (dense
/// per-object row names `_<id>` in id order) that re-parses to the same
/// model. This is the byte sequence the model hash is taken over.
pub fn serialize(model: &Model) -> String {
    write_value(&canonical_value(model))
}

/// The model as a JSON value in canonical shape: sorted enumerations,
/// dense per-object row names, total per-arrow tables.
pub fn canonical_value(model: &Model) -> Value {
    obj_vec(
        base_sections(model)
            .chain(additive_sections(model))
            .collect(),
    )
}

/// The always-present top-level sections, in document order.
fn base_sections(model: &Model) -> impl Iterator<Item = (&'static str, Value)> {
    [
        (
            "format_version",
            string(&format!(
                "{}.{}",
                model.format_version.major, model.format_version.minor
            )),
        ),
        ("instance", instance_value(model)),
        ("schema", schema_value(model)),
    ]
    .into_iter()
}

/// The additive sections (1.1 `schema_map`, 1.2 `rule_presentation`, 1.4
/// `instance_map`), emitted only when present (non-empty for the map):
/// earlier documents keep their identity (the ledger's content addressing).
fn additive_sections(model: &Model) -> impl Iterator<Item = (&'static str, Value)> {
    [
        model
            .schema_map
            .as_ref()
            .map(|map| ("schema_map", schema_map_value(map))),
        model
            .rule_presentation
            .as_ref()
            .map(|p| ("rule_presentation", rule_presentation_value(p))),
        model
            .instance_map
            .as_ref()
            .filter(|map| !map.maps.is_empty())
            .map(|map| ("instance_map", instance_map_value(map))),
    ]
    .into_iter()
    .flatten()
}

/// The canonical `schema` section: sorted objects, arrows, equations,
/// keys, coproducts, and pullbacks (equations sorted by their canonical
/// sort key — the parser already stores them sorted, but constructed
/// values must serialize the same way, specodelic's `schema_export`
/// discipline).
fn schema_value(model: &Model) -> Value {
    schema_section(&model.schema)
}

/// The canonical `schema` section: sorted objects, arrows, equations,
/// keys, coproducts, and pullbacks (sorted by canonical sort key;
/// empty key/coproduct/pullback/stored lists omitted — hash-neutral,
/// design Decision 1).
fn schema_section(schema: &Schema) -> Value {
    let equations = sorted(&schema.equations, |a, b| a.sort_key().cmp(&b.sort_key()));
    let keys = sorted(&schema.keys, |a, b| a.sort_key().cmp(&b.sort_key()));
    let coproducts = coproduct_values(schema);
    let pullbacks = pullback_values(schema);
    let arrows = arrow_values(schema);
    let equation_values: Vec<Value> = equations.iter().map(|e| equation_value(e)).collect();
    let entries = [
        (
            "objects",
            Value::Array(schema.objects.keys().map(|o| string(&o.0)).collect()),
        ),
        ("arrows", Value::Array(arrows)),
        ("equations", Value::Array(equation_values)),
    ]
    .into_iter()
    .chain(optional_entries(&keys, coproducts, pullbacks))
    .chain(order_entries(schema))
    // Additive `schema.stored` (ticket `catherine-kw9.3`); omitted when empty.
    .chain(stored_entry(schema));
    obj_vec(entries.collect())
}

/// The additive `schema.orders` entry (omitted when empty —
/// hash-neutral, the keys/coproducts/pullbacks discipline).
fn order_entries(schema: &Schema) -> Option<(&'static str, Value)> {
    (!schema.orders.is_empty()).then(|| {
        let orders = sorted(&schema.orders, |a, b| a.sort_key().cmp(&b.sort_key()));
        (
            "orders",
            Value::Array(orders.iter().map(|order| order_value(order)).collect()),
        )
    })
}

/// One canonical order entry: the object, the closure endomorphism, the
/// predicate family in declared member order (each member's arrows in
/// declared order), the optional Galois connection (omitted when absent
/// — hash-neutral), and the constraint status.
fn order_value(order: &Order) -> Value {
    let connection = order.connection.as_ref().map(|connection| {
        (
            "connection",
            obj([
                ("peer", string(&connection.peer.0)),
                ("f", string(&connection.f.0)),
                ("g", string(&connection.g.0)),
            ]),
        )
    });
    let fields = [
        Some(("object", string(&order.object.0))),
        Some(("closure", string(&order.closure.0))),
        Some((
            "predicates",
            Value::Array(
                order
                    .predicates
                    .iter()
                    .map(|member| Value::Array(member.iter().map(|a| string(&a.0)).collect()))
                    .collect(),
            ),
        )),
        connection,
        Some(("status", string(order.status.as_str()))),
    ];
    obj_vec(fields.into_iter().flatten().collect())
}

/// The canonical key, coproduct, and pullback entries (omitted when
/// empty).
fn optional_entries(
    keys: &[&Key],
    coproducts: Vec<Value>,
    pullbacks: Vec<Value>,
) -> Vec<(&'static str, Value)> {
    [
        (!keys.is_empty()).then(|| {
            (
                "keys",
                Value::Array(keys.iter().map(|key| key_value(key)).collect()),
            )
        }),
        (!coproducts.is_empty()).then_some(("coproducts", Value::Array(coproducts))),
        (!pullbacks.is_empty()).then_some(("pullbacks", Value::Array(pullbacks))),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The additive `schema.stored` entry (`None` when empty).
fn stored_entry(schema: &Schema) -> Option<(&'static str, Value)> {
    (!schema.stored.is_empty()).then(|| {
        (
            "stored",
            Value::Object(
                schema
                    .stored
                    .iter()
                    .map(|(arrow, column)| (arrow.0.clone(), string(column)))
                    .collect(),
            ),
        )
    })
}

/// The canonical arrow entries, in sorted name order.
fn arrow_values(schema: &Schema) -> Vec<Value> {
    schema
        .arrows
        .iter()
        .map(|(name, arrow)| {
            obj([
                ("name", string(&name.0)),
                ("src", string(&arrow.src.0)),
                ("tgt", string(&arrow.tgt.0)),
            ])
        })
        .collect()
}

/// The canonical coproduct entries, sorted by `(object, arrows, status)`
/// — the parser's storage order, applied defensively to constructed
/// schemas.
fn coproduct_values(schema: &Schema) -> Vec<Value> {
    let coproducts = sorted(&schema.coproducts, |a, b| a.sort_key().cmp(&b.sort_key()));
    coproducts
        .iter()
        .map(|coproduct| coproduct_value(coproduct))
        .collect()
}

/// The slice's items in canonical sort-key order (the parser stores them
/// sorted, but constructed values must serialize the same way —
/// specodelic's `schema_export` discipline).
pub(super) fn sorted<T>(items: &[T], key: impl Fn(&T, &T) -> std::cmp::Ordering) -> Vec<&T> {
    let mut ordered: Vec<&T> = items.iter().collect();
    ordered.sort_by(|a, b| key(a, b));
    ordered
}

/// One canonical coproduct entry: the object, its injection arrows in
/// declared order, and the constraint status.
fn coproduct_value(coproduct: &Coproduct) -> Value {
    obj([
        ("object", string(&coproduct.object.0)),
        (
            "arrows",
            Value::Array(
                coproduct
                    .arrows
                    .iter()
                    .map(|arrow| string(&arrow.0))
                    .collect(),
            ),
        ),
        ("status", string(coproduct.status.as_str())),
    ])
}

/// One canonical key entry: the object, its arrow sequence in declared
/// order, and the constraint status.
fn key_value(key: &Key) -> Value {
    obj([
        ("object", string(&key.object.0)),
        (
            "arrows",
            Value::Array(key.arrows.iter().map(|arrow| string(&arrow.0)).collect()),
        ),
        ("status", string(key.status.as_str())),
    ])
}

/// The canonical `schema_map` section: the validated target schema plus
/// the object/arrow assignments (dropped elements as `null`).
fn schema_map_value(map: &SchemaMap) -> Value {
    obj_vec(vec![
        ("target_schema", schema_section(&map.target)),
        (
            "objects",
            assignments_value(&map.objects, |target| string(&target.0)),
        ),
        ("arrows", assignments_value(&map.arrows, path)),
    ])
}

/// One assignment map as a JSON object, `None` mapped to `null`.
fn assignments_value<T, U>(assignments: &BTreeMap<Ident, Option<T>>, value: U) -> Value
where
    U: Fn(&T) -> Value,
{
    Value::Object(
        assignments
            .iter()
            .map(|(key, assignment)| {
                let value = match assignment {
                    Some(assignment) => value(assignment),
                    None => Value::Null,
                };
                (key.0.clone(), value)
            })
            .collect(),
    )
}

/// The canonical `rule_presentation` section: columns sorted by name, the
/// rules in priority order (written order is semantic — never sorted), and
/// the policy only when declared.
fn rule_presentation_value(presentation: &RulePresentation) -> Value {
    let columns: Vec<Value> = presentation
        .columns
        .iter()
        .map(|(name, column_type)| {
            obj([
                ("name", string(&name.0)),
                ("type", string(column_type.as_str())),
            ])
        })
        .collect();
    let rules: Vec<Value> = presentation.rules.iter().map(rule_value).collect();
    let entries = [
        Some(("domain", string(&presentation.domain.0))),
        Some(("columns", Value::Array(columns))),
        Some(("rules", Value::Array(rules))),
        presentation
            .policy
            .map(|policy| ("policy", string(policy.as_str()))),
    ];
    obj_vec(entries.into_iter().flatten().collect())
}

/// One canonical rule entry.
fn rule_value(rule: &Rule) -> Value {
    obj([
        ("name", string(&rule.name.0)),
        ("action", string(&rule.action)),
        ("predicate", predicate_value(&rule.predicate)),
    ])
}

/// One canonical equation entry.
fn equation_value(equation: &Equation) -> Value {
    obj([
        ("lhs", path(&equation.lhs)),
        ("rationale", string(&equation.rationale)),
        ("rhs", path(&equation.rhs)),
        ("status", string(equation.status.as_str())),
    ])
}

pub(super) fn obj<const N: usize>(entries: [(&str, Value); N]) -> Value {
    obj_vec(entries.into_iter().collect())
}

pub(super) fn obj_vec(entries: Vec<(&str, Value)>) -> Value {
    Value::Object(
        entries
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    )
}

pub(super) fn string(s: &str) -> Value {
    Value::String(s.to_string())
}

fn path(p: &crate::model::Path) -> Value {
    Value::Array(p.0.iter().map(|i| string(&i.0)).collect())
}

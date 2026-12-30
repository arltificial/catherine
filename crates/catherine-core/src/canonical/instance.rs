//! The canonical `instance` and `instance_map` sections. Split out of
//! `value.rs` verbatim (mechanical lint refactor); no behavior change.

use super::value::{obj, obj_vec, string};
use crate::model::{InstanceMap, Model, RowId};
use serde_json::{Map, Value};

/// The canonical `instance_map` section: entries in object order, each
/// entry's rows keyed by the source instance's dense row name and carrying
/// the declared target row name verbatim.
pub(super) fn instance_map_value(map: &InstanceMap) -> Value {
    let maps: Vec<Value> = map
        .maps
        .iter()
        .filter(|(_, rows)| !rows.is_empty())
        .map(|(object, rows)| {
            let emitted: Map<String, Value> = rows
                .iter()
                .map(|(row, target)| (row_name(row.0), string(&target.0)))
                .collect();
            obj([
                ("object", string(&object.0)),
                ("rows", Value::Object(emitted)),
            ])
        })
        .collect();
    obj([("maps", Value::Array(maps))])
}

/// The canonical `instance` section: dense per-object row names and total
/// per-arrow tables.
pub(super) fn instance_value(model: &Model) -> Value {
    let rows: Map<String, Value> = model
        .instance
        .rows
        .iter()
        .map(|(object, ids)| {
            let names: Vec<Value> = (0..ids.len()).map(|i| string(&row_name(i))).collect();
            (object.0.clone(), Value::Array(names))
        })
        .collect();
    let tables: Map<String, Value> = model
        .instance
        .values
        .iter()
        .map(|(arrow, cells)| (arrow.0.clone(), table_value(cells)))
        .collect();
    let mut entries = vec![
        ("rows", Value::Object(rows)),
        ("tables", Value::Object(tables)),
    ];
    if let Some(value) = completeness_value(model) {
        entries.push(("completeness", value));
    }
    if let Some(value) = scales_value(model) {
        entries.push(("scales", value));
    }
    obj_vec(entries)
}

/// The canonical scale map, sorted; absent or empty emits nothing.
fn scales_value(model: &Model) -> Option<Value> {
    let scales = model.scales.as_ref()?;
    if scales.by_arrow.is_empty() {
        return None;
    }
    Some(Value::Object(
        scales
            .by_arrow
            .iter()
            .map(|(arrow, scale)| {
                (
                    arrow.0.clone(),
                    serde_json::json!({
                        "divisor": scale.divisor,
                        "values": scale
                            .values
                            .iter()
                            .map(|(spelling, number)| (spelling.0.clone(), serde_json::json!(number.get())))
                            .collect::<serde_json::Map<String, Value>>(),
                    }),
                )
            })
            .collect(),
    ))
}

/// The canonical completeness set, sorted; absent or empty emits nothing.
fn completeness_value(model: &Model) -> Option<Value> {
    let objects = &model.completeness.as_ref()?.objects;
    if objects.is_empty() {
        return None;
    }
    Some(Value::Array(
        objects.iter().map(|object| string(&object.0)).collect(),
    ))
}

/// One arrow's canonical table: keys and values spelled as dense row
/// names, dangling cells as `null`.
fn table_value(cells: &[Option<RowId>]) -> Value {
    let emitted: Map<String, Value> = cells
        .iter()
        .enumerate()
        .map(|(i, cell)| {
            let value = match cell {
                Some(RowId(j)) => string(&row_name(*j)),
                None => Value::Null,
            };
            (row_name(i), value)
        })
        .collect();
    Value::Object(emitted)
}

/// The presentation spelling of a dense row id inside serialized bytes:
/// `_`-prefixed so it is a valid ident (leading digits are
/// `invalid_ident`).
fn row_name(i: usize) -> String {
    format!("_{i}")
}

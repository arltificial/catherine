//! Purpose: the presentation row names the parser normalizes away
//! (openspec change `add-rules-projection`, kernel seam 1) — a side table
//! beside the parsed model, never inside it.
//!
//! Responsibilities: [`RowNames`] (object → declared row names indexed by
//! dense [`RowId`]) and [`row_names`], which builds it from the parser's
//! name index; the unit tests pin the dense-id ordering, `parse` equality,
//! and the empty-object entry.
//!
//! Rationale: `Instance` equality, the canonical bytes, and the model
//! hash must stay name-blind (the canonical writer synthesizes `_<i>`
//! labels), while a caller that has to *spell* a value — the
//! `rules --project` bridge — needs the names the parser validated. One
//! side table serves the second need without teaching the kernel's data
//! model a name, and this module split keeps `parse/mod.rs` inside the
//! repo's file-size gate.

use crate::model::{Ident, RowId};
use std::collections::BTreeMap;

/// The presentation names the parser normalizes away, indexed by dense
/// `RowId` per object: `RowNames[object][row.0]` is that row's declared
/// name. Deliberately *outside* [`Model`]: `Instance` equality, the
/// canonical bytes, and the model hash stay name-independent (the
/// canonical writer synthesizes dense `_<i>` labels), so a caller that
/// needs to spell a value — the `rules --project` bridge — reads this
/// side table instead of teaching the kernel's data model a name.
pub type RowNames = BTreeMap<Ident, Vec<Ident>>;

/// The presentation names, indexed by dense [`RowId`]: every declared
/// object gets an entry (an object with no rows gets an empty one), and
/// each name vector is ordered by row id, i.e. sorted-name order.
pub(super) fn row_names(
    objects: &BTreeMap<Ident, ()>,
    row_index: &BTreeMap<String, BTreeMap<String, RowId>>,
) -> RowNames {
    objects
        .keys()
        .map(|object| {
            let mut pairs: Vec<(&String, RowId)> = row_index
                .get(&object.0)
                .map(|names| names.iter().map(|(name, row)| (name, *row)).collect())
                .unwrap_or_default();
            pairs.sort_by_key(|(_, row)| row.0);
            let names = pairs
                .into_iter()
                .map(|(name, _)| Ident(name.clone()))
                .collect();
            (object.clone(), names)
        })
        .collect()
}

/// Instance rows: declared object keys, per-list ident and duplicate
/// checks, then dense ids in sorted-name order — the sorted enumeration
/// is the first-reference order (design Decision 4).
pub(super) fn check_rows(
    instance: &super::schema::RawInstance,
    objects: &BTreeMap<Ident, ()>,
    spans: &super::spans::Spans,
) -> Result<BTreeMap<String, BTreeMap<String, RowId>>, crate::error::ParseError> {
    super::check_dup_keys(spans, "/instance/rows", "in instance rows")?;
    for obj_name in instance.rows.keys() {
        if !objects.contains_key(&Ident(obj_name.clone())) {
            return Err(spans.syntax_key(
                "/instance/rows",
                obj_name,
                format!("instance rows name undeclared object `{obj_name}`"),
            ));
        }
    }
    let row_index: BTreeMap<String, BTreeMap<String, RowId>> = instance
        .rows
        .iter()
        .map(|(obj_name, rows)| Ok((obj_name.clone(), row_ids(obj_name, rows, spans)?)))
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    Ok(row_index)
}

/// The declared closed-world sets (`instance.completeness`, format 1.10,
/// openspec change `add-declared-completeness`): object names whose
/// declared row sets are the complete set. Every name must be a declared
/// schema object and a well-formed ident; a repeated name is a duplicate
/// declaration, never a silent dedup (tolerance inside an accepted
/// version could only hide typos); an absent or empty list is `None`
/// (hash-neutral). Stored sorted — file order is presentation.
pub(super) fn check_completeness(
    instance: &super::schema::RawInstance,
    objects: &BTreeMap<Ident, ()>,
    spans: &super::spans::Spans,
) -> Result<Option<crate::model::Completeness>, crate::error::ParseError> {
    let names = &instance.completeness;
    if names.is_empty() {
        return Ok(None);
    }
    let mut declared = std::collections::BTreeSet::new();
    for (i, name) in names.iter().enumerate() {
        check_declaration_name(i, name, objects, spans)?;
        if !declared.insert(Ident(name.clone())) {
            return Err(spans.semantic(
                &format!("/instance/completeness/{i}"),
                crate::error::ErrorCode::DuplicateIdent,
                format!("duplicate completeness declaration `{name}`"),
            ));
        }
    }
    Ok(Some(crate::model::Completeness {
        objects: declared,
    }))
}

/// The declared per-arrow numeric scales (`instance.scales`, format
/// 1.11, beads `catherine-s3t`): the positive integer divisor that
/// makes a numeric difference read as one full unit of disagreement
/// (design note `docs/design/consistency-radius-2026-12-30.md`). Every
/// key must be a declared schema arrow; a zero divisor is rejected — it
/// divides by zero and asserts nothing about nearness. Absent or empty
/// is `None` (hash-neutral).
pub(super) fn check_scales(
    instance: &super::schema::RawInstance,
    arrows: &BTreeMap<Ident, crate::model::Arrow>,
    spans: &super::spans::Spans,
) -> Result<Option<crate::model::Scales>, crate::error::ParseError> {
    let raw = &instance.scales;
    if raw.is_empty() {
        return Ok(None);
    }
    let ctx = ScaleCtx { arrows, spans };
    let by_arrow = raw
        .iter()
        .map(|(name, raw_scale)| check_scale_entry(&ctx, name, raw_scale))
        .collect::<Result<std::collections::BTreeMap<_, _>, crate::error::ParseError>>()?;
    Ok(Some(crate::model::Scales { by_arrow }))
}

/// The declared arrows and the span scan the scale entries check
/// against.
struct ScaleCtx<'a> {
    arrows: &'a BTreeMap<Ident, crate::model::Arrow>,
    spans: &'a super::spans::Spans,
}

/// One scale entry: the arrow must be declared, the divisor strictly
/// positive, every mapped number finite.
fn check_scale_entry(
    ctx: &ScaleCtx<'_>,
    name: &str,
    raw_scale: &super::schema::RawArrowScale,
) -> Result<(Ident, crate::model::ArrowScale), crate::error::ParseError> {
    let node = format!("/instance/scales/{name}");
    if !ctx.arrows.contains_key(&Ident(name.to_string())) {
        return Err(ctx.spans.syntax_key(
            "/instance/scales",
            name,
            format!("instance scales name undeclared arrow `{name}`"),
        ));
    }
    if raw_scale.divisor == 0 {
        return Err(ctx
            .spans
            .syntax(&node, "instance scale must be a positive number"));
    }
    let values = check_scale_values(ctx.spans, &node, raw_scale)?;
    Ok((
        Ident(name.to_string()),
        crate::model::ArrowScale {
            divisor: raw_scale.divisor,
            values,
        },
    ))
}

/// One scale entry's value map: every spelling an identifier, every
/// mapped number finite.
fn check_scale_values(
    spans: &super::spans::Spans,
    node: &str,
    raw_scale: &super::schema::RawArrowScale,
) -> Result<
    std::collections::BTreeMap<Ident, crate::model::MappedNumber>,
    crate::error::ParseError,
> {
    raw_scale
        .values
        .iter()
        .map(|(spelling, number)| {
            let mapped = crate::model::MappedNumber::finite(*number).ok_or_else(|| {
                spans.syntax(node, "instance scale must map to a finite number")
            })?;
            Ok((Ident(spelling.clone()), mapped))
        })
        .collect::<Result<std::collections::BTreeMap<_, _>, crate::error::ParseError>>()
}

/// One completeness name: ident charset, then declaredness — the
/// declaration may only name schema objects.
fn check_declaration_name(
    index: usize,
    name: &str,
    objects: &BTreeMap<Ident, ()>,
    spans: &super::spans::Spans,
) -> Result<(), crate::error::ParseError> {
    let node = format!("/instance/completeness/{index}");
    super::schema::check_ident(spans, &node, name)?;
    if !objects.contains_key(&Ident(name.to_string())) {
        return Err(spans.syntax_key(
            "/instance/completeness",
            name,
            format!("instance completeness names undeclared object `{name}`"),
        ));
    }
    Ok(())
}

/// One object's rows: ident charset + duplicate check, then dense ids in
/// sorted-name order.
fn row_ids(
    obj_name: &str,
    rows: &[String],
    spans: &super::spans::Spans,
) -> Result<BTreeMap<String, RowId>, crate::error::ParseError> {
    let mut seen = BTreeMap::new();
    for (j, row) in rows.iter().enumerate() {
        let node = format!("/instance/rows/{obj_name}/{j}");
        super::schema::check_ident(spans, &node, row)?;
        if seen.contains_key(row) {
            return Err(spans.semantic(
                &node,
                crate::error::ErrorCode::DuplicateIdent,
                format!("duplicate row ident `{row}` on object `{obj_name}`"),
            ));
        }
        seen.insert(row.clone(), ());
    }
    Ok(seen
        .keys()
        .enumerate()
        .map(|(i, name)| (name.clone(), RowId(i)))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::{parse, parse_with_rows};

    /// Rows declared out of order: the name table must follow the dense
    /// ids the model carries (sorted-name order), not the file order.
    const DOC: &str = r#"{
        "format_version": "1.0",
        "schema": {"objects": ["Thing"], "arrows": [], "equations": []},
        "instance": {
            "rows": {"Thing": ["zeta", "alpha", "mu"]},
            "tables": {}
        }
    }"#;

    #[test]
    fn row_names_follow_the_dense_row_ids() {
        let (model, names) = parse_with_rows(DOC).expect("the document parses");
        let thing = Ident("Thing".to_string());
        assert_eq!(
            names[&thing],
            vec![
                Ident("alpha".to_string()),
                Ident("mu".to_string()),
                Ident("zeta".to_string()),
            ],
            "names indexed by dense RowId, i.e. sorted-name order"
        );
        assert_eq!(
            model.instance.rows[&thing],
            vec![RowId(0), RowId(1), RowId(2)],
            "the model keeps only the dense ids"
        );
    }

    /// The side table is additive: `parse` is exactly `parse_with_rows().0`.
    #[test]
    fn parse_returns_the_same_model_without_the_names() {
        let (with_rows, _) = parse_with_rows(DOC).expect("the document parses");
        assert_eq!(parse(DOC).expect("the document parses"), with_rows);
    }

    /// Every declared object has an entry, including one with no rows.
    #[test]
    fn row_names_cover_objects_without_rows() {
        let (_, names) = parse_with_rows(
            r#"{
                "format_version": "1.0",
                "schema": {"objects": ["Empty"], "arrows": [], "equations": []},
                "instance": {"rows": {}, "tables": {}}
            }"#,
        )
        .expect("the document parses");
        assert_eq!(names[&Ident("Empty".to_string())], Vec::<Ident>::new());
    }
}

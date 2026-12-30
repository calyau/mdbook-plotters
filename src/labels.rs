use anyhow::{Context, Result, bail};
use mathscribe::{
    DataScalar, DocumentEvaluation, PublicationError, RowOffset, TableColumn, ValueRef,
};

fn valid_name(s: &str, path: bool) -> bool {
    !s.is_empty()
        && s.split('.').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'_' || (!path && c == b'-'))
        })
}

// Validate names independently of whether a selection has a first coordinate.
fn validate_unmatched_binding(reference: ValueRef<'_>, run: &DocumentEvaluation) -> Result<()> {
    match reference {
        ValueRef::SelectedColumn { column, .. } if run.column(column).is_none() => {
            return Err(PublicationError::UnknownName(column.into()).into());
        }
        ValueRef::SelectedField { path, .. } => {
            let publication = run.publication();
            let table = publication.table(&[TableColumn::Coordinate], None)?;
            let mut failure = None;
            for row in table.rows() {
                match publication.resolve(ValueRef::Field {
                    path,
                    coordinate: row.coordinate(),
                }) {
                    Ok(_) => return Ok(()),
                    Err(error) => failure = Some(error),
                }
            }
            if let Some(error) = failure {
                return Err(error).with_context(|| format!("unknown or unusable field {path}"));
            }
            bail!("cannot validate field {path} without input coordinates");
        }
        _ => {}
    }
    Ok(())
}

// Resolve a closed set of tokens. Missing matches still undergo syntax checks.
pub(crate) fn resolve(
    template: &str,
    run: &DocumentEvaluation,
    selection: Option<&str>,
    matched: bool,
) -> Result<String> {
    let mut out = String::new();
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                out.push('{');
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                out.push('}');
            }
            '{' => {
                let mut token = String::new();
                loop {
                    match chars.next() {
                        Some('}') => break,
                        Some('{') | None => bail!("nested or unclosed label token"),
                        Some(c) => token.push(c),
                    }
                }
                let reference = if token == "first" {
                    selection.context("first requires an annotation")?;
                    None
                } else if let Some(name) = token.strip_prefix("param:") {
                    if !valid_name(name, false) {
                        bail!("invalid parameter token");
                    }
                    Some(ValueRef::Parameter(name))
                } else if let Some((kind, name)) = token.split_once(':') {
                    let selection = selection.context("selected token requires an annotation")?;
                    if !valid_name(name, matches!(kind, "field" | "next")) {
                        bail!("invalid label token {token}");
                    }
                    Some(match kind {
                        "field" => ValueRef::SelectedField {
                            selection,
                            path: name,
                            offset: RowOffset::Current,
                        },
                        "next" => ValueRef::SelectedField {
                            selection,
                            path: name,
                            offset: RowOffset::Next,
                        },
                        "result" => ValueRef::SelectedColumn {
                            selection,
                            column: name,
                        },
                        _ => bail!("unknown label token {token}"),
                    })
                } else {
                    bail!("unknown label token {token}");
                };
                if let Some(reference) = reference {
                    if !matched && !matches!(reference, ValueRef::Parameter(_)) {
                        validate_unmatched_binding(reference, run)
                            .with_context(|| format!("label token {token}"))?;
                        continue;
                    }
                    let cell = run
                        .publication()
                        .resolve(reference)
                        .with_context(|| format!("label token {token}"))?;
                    out.push_str(cell.text());
                    if let Some(unit) = cell.unit() {
                        out.push(' ');
                        out.push_str(unit);
                    }
                } else if matched {
                    let cell = run.publication().resolve(ValueRef::SelectedCoordinate(
                        selection.context("missing selection")?,
                    ))?;
                    out.push_str(cell.text());
                }
            }
            '}' => bail!("unmatched closing label brace"),
            _ => out.push(c),
        }
    }
    Ok(out)
}

pub(crate) fn tick_text(run: &DocumentEvaluation, path: &str, coordinate: i64) -> Result<String> {
    let cell = run
        .publication()
        .resolve(ValueRef::Field { path, coordinate })?;
    match cell.value() {
        DataScalar::Text(s) => Ok(s.clone()),
        _ => bail!("tick-label field {path} at {coordinate} must be text"),
    }
}

use anyhow::{Result, bail};
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag};
use std::ops::Range;

pub(crate) struct Fence<'a> {
    pub range: Range<usize>,
    pub body: String,
    pub line: usize,
    pub _source: std::marker::PhantomData<&'a str>,
}

pub(crate) fn fences(text: &str) -> Result<Vec<Fence<'_>>> {
    let mut depth = 0usize;
    let mut found = Vec::new();
    let mut active: Option<(Range<usize>, usize, String)> = None;
    for (event, range) in Parser::new(text).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info)))
                if info.trim() == "plotters" =>
            {
                let line = text[..range.start].bytes().filter(|b| *b == b'\n').count() + 1;
                if depth != 0 {
                    bail!("line {line}: plotters fences in containers are unsupported");
                }
                let raw = &text[range.clone()];
                let mut lines = raw.lines();
                let opening = lines.next().unwrap_or_default().trim_start();
                let marker = opening.chars().next().unwrap_or_default();
                let count = opening.chars().take_while(|c| *c == marker).count();
                let last = lines.last().unwrap_or_default().trim();
                if count < 3 || !last.chars().all(|c| c == marker) || last.len() < count {
                    bail!("line {line}: unclosed plotters fence");
                }
                active = Some((range, line, String::new()));
                depth += 1;
            }
            Event::Start(_) => depth += 1,
            Event::Text(t) if active.is_some() => {
                if let Some((_, _, body)) = &mut active {
                    body.push_str(&t);
                }
            }
            Event::End(_) => {
                depth = depth.saturating_sub(1);
                if depth == 0
                    && let Some((range, line, body)) = active.take()
                {
                    found.push(Fence {
                        range,
                        line,
                        body,
                        _source: std::marker::PhantomData,
                    });
                }
            }
            _ => {}
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recognizes_only_exact_top_level_fences() {
        let text = "inline `plotters`\r\n\r\n    ```plotters\r\n\r\n````text\n```plotters\nx\n```\n````\n\n~~~plotters\r\nx = 1\r\n~~~\r\n";
        let f = fences(text).unwrap();
        assert_eq!(f.len(), 1);
        assert!(text[f[0].range.clone()].starts_with("~~~plotters"));
        assert_eq!(f[0].body.trim(), "x = 1");
        assert!(fences("> ```plotters\n> x\n> ```\n").is_err());
        assert!(fences("```plotters\nx\n").is_err());
    }
}

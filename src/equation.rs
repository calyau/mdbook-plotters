//! Read the published presentation MathML without evaluating it.
use anyhow::{Context, Result, bail};
use roxmltree::Node;

pub(crate) fn readable(xml: &str) -> Result<String> {
    let doc = roxmltree::Document::parse(xml).context("invalid MathML")?;
    walk(doc.root_element())
}

fn walk(node: Node<'_, '_>) -> Result<String> {
    if node.tag_name().namespace() != Some("http://www.w3.org/1998/Math/MathML") {
        bail!("unexpected MathML namespace");
    }
    let children: Vec<_> = node.children().filter(Node::is_element).collect();
    let tag = node.tag_name().name();
    match tag {
        "mi" | "mn" | "mo" | "mtext" if children.is_empty() => {
            Ok(node.text().unwrap_or("").to_owned())
        }
        "mspace" if children.is_empty() => Ok(" ".into()),
        "math" | "mrow" => children
            .into_iter()
            .map(walk)
            .collect::<Result<Vec<_>>>()
            .map(|v| v.join(" ")),
        "mfrac" | "msub" | "msup" if children.len() == 2 => {
            let a = walk(children[0])?;
            let b = walk(children[1])?;
            Ok(match tag {
                "mfrac" => format!("({a}) divided by ({b})"),
                "msub" => format!("{a} subscript ({b})"),
                _ => format!("{a} superscript ({b})"),
            })
        }
        "msqrt" => Ok(format!(
            "square root of ({})",
            children
                .into_iter()
                .map(walk)
                .collect::<Result<Vec<_>>>()?
                .join(" ")
        )),
        _ => bail!("unsupported MathML element or arity: {tag}"),
    }
}

#[cfg(test)]
mod tests {
    use super::readable;

    #[test]
    fn structures_preserve_grouping_and_reject_unknown_elements() {
        let math = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><msub><mi>f</mi><mrow><mi>n</mi><mo>+</mo><mn>1</mn></mrow></msub><msub><mi>f</mi><mi>n</mi></msub></mfrac></math>"#;
        assert_eq!(
            readable(math).unwrap(),
            "(f subscript (n + 1)) divided by (f subscript (n))"
        );
        assert!(
            readable(
                r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mystery>x</mystery></math>"#
            )
            .is_err()
        );
        assert!(readable(r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mi>x</mi></mfrac></math>"#).is_err());
    }
}

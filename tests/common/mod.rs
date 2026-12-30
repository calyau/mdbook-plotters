#![allow(dead_code)]
use serde_json::Value;
pub fn plot(data: &Value, index: usize) -> (f64, f64, f64, f64) {
    let p = &data["layout"][index]["plot"];
    (
        p["x"].as_f64().unwrap(),
        p["y"].as_f64().unwrap(),
        p["w"].as_f64().unwrap(),
        p["h"].as_f64().unwrap(),
    )
}
pub fn texts(svg: &str) -> Vec<(String, f64, f64, String)> {
    let doc = roxmltree::Document::parse(svg).unwrap();
    doc.descendants()
        .filter_map(|n| {
            Some((
                n.attribute("data-text")?.to_owned(),
                n.attribute("data-x")?.parse().ok()?,
                n.attribute("data-y")?.parse().ok()?,
                n.attribute("data-anchor")?.to_owned(),
            ))
        })
        .collect()
}

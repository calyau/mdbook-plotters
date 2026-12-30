mod common;
use mdbook_preprocessor::{
    PreprocessorContext,
    book::{Book, Chapter},
    config::Config,
};
use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Output, Stdio},
};

const EXAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/examples/explanatory-figures/src/study"
);
const SHARED: &str = r#"calculation = "calculations/harmonics.toml"
layout = "vertical"
[x]
range = [14,24]
tick-step = 1
[[panel]]
title = "Intervals <&>"
type = "line-points"
y = "column:interval"
[panel.equation]
expression = "interval"
[[panel]]
title = "Keys"
type = "line-points"
y = "field:midi.number"
"#;

fn setup() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    let dest = root.path().join("src/study");
    fs::create_dir_all(dest.join("calculations")).unwrap();
    fs::create_dir_all(dest.join("data")).unwrap();
    for file in [
        "harmonics.toml",
        "ideal.toml",
        "population.toml",
        "population.json",
    ] {
        fs::copy(
            Path::new(EXAMPLE).join("calculations").join(file),
            dest.join("calculations").join(file),
        )
        .unwrap();
    }
    for file in ["c2.json", "tonnetz.json"] {
        fs::copy(
            Path::new(EXAMPLE).join("data").join(file),
            dest.join("data").join(file),
        )
        .unwrap();
    }
    root
}

fn run(root: &Path, fence: &str) -> Output {
    let mut config = Config::default();
    config
        .set(
            "preprocessor.plotters",
            json!({"allow-source-writes":true,"assets":"plots"}),
        )
        .unwrap();
    let ctx = PreprocessorContext::new(root.into(), config, "html".into());
    let content = format!("```plotters\n{fence}\n```\n");
    let book = Book::new_with_items(vec![
        Chapter::new("Study", content, "study/README.md", vec![]).into(),
    ]);
    let mut child = Command::new(env!("CARGO_BIN_EXE_mdbook-plotters"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    serde_json::to_writer(child.stdin.as_mut().unwrap(), &(ctx, book)).unwrap();
    drop(child.stdin.take());
    child.wait_with_output().unwrap()
}

fn success(root: &Path, fence: &str) -> (Value, String, String) {
    let out = run(root, fence);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let book: Value = serde_json::from_slice(&out.stdout).unwrap();
    let html = book["items"][0]["Chapter"]["content"]
        .as_str()
        .unwrap()
        .to_owned();
    let name = html
        .split("href=\"plots/")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let base = root.join("src/study/plots");
    let svg = fs::read_to_string(base.join(name)).unwrap();
    let data = fs::read_to_string(base.join(name.replace(".svg", ".json"))).unwrap();
    (serde_json::from_str(&data).unwrap(), svg, html)
}
fn attr(s: &str, name: &str) -> f64 {
    s.split_once(&format!("{name}=\""))
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap()
        .parse()
        .unwrap()
}
fn xy(v: &Value) -> (f64, f64) {
    (v[0].as_f64().unwrap(), v[1].as_f64().unwrap())
}

#[test]
fn c2_independent_domains_mathml_and_svg() {
    let root = setup();
    let (data, svg, html) = success(root.path(), SHARED);
    let raw: Value =
        serde_json::from_slice(&fs::read(root.path().join("src/study/data/c2.json")).unwrap())
            .unwrap();
    let mut rows = raw["series"].as_array().unwrap().clone();
    rows.sort_by_key(|r| r["partial"].as_i64().unwrap());
    assert_eq!(rows.len(), 33);
    let a = &data["panels"][0];
    let b = &data["panels"][1];
    assert_eq!(a["domain"].as_array().unwrap().len(), 32);
    assert_eq!(b["domain"].as_array().unwrap().len(), 33);
    assert_eq!(a["domain"][31], 32.0);
    assert_eq!(b["domain"][32], 33.0);
    assert_eq!(a["points"].as_array().unwrap().len(), 11);
    assert_eq!(b["points"].as_array().unwrap().len(), 11);
    for i in 0..32 {
        let n = rows[i]["partial"].as_i64().unwrap();
        let f = rows[i]["frequency_hz"].as_f64().unwrap();
        let next = rows[i + 1]["frequency_hz"].as_f64().unwrap();
        let expected = 1200.0 * (next / f).log2();
        assert_eq!(a["domain"][i], n as f64);
        if (14..=24).contains(&n) {
            let (x, y) = xy(&a["points"][(n - 14) as usize]);
            assert_eq!(x, n as f64);
            assert!((y - expected).abs() < 1e-10);
        }
    }
    for r in &rows {
        let n = r["partial"].as_i64().unwrap();
        let midi = r["midi"]["number"].as_i64().unwrap();
        if (14..=24).contains(&n) {
            assert_eq!(xy(&b["points"][(n - 14) as usize]), (n as f64, midi as f64));
        }
    }
    let full_request = SHARED
        .replace("[14,24]", "[1,33]")
        .replace("tick-step = 1", "tick-step = 2");
    let (full, _, _) = success(root.path(), &full_request);
    for (i, pair) in rows.windows(2).enumerate() {
        let expected = 1200.0
            * (pair[1]["frequency_hz"].as_f64().unwrap()
                / pair[0]["frequency_hz"].as_f64().unwrap())
            .log2();
        let (x, y) = xy(&full["panels"][0]["points"][i]);
        assert_eq!(x, pair[0]["partial"].as_f64().unwrap());
        assert!((y - expected).abs() < 1e-10);
    }
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(
            xy(&full["panels"][1]["points"][i]),
            (
                row["partial"].as_f64().unwrap(),
                row["midi"]["number"].as_f64().unwrap()
            )
        );
    }
    assert!(html.contains("Intervals &lt;&amp;&gt;"));
    assert!(html.contains("<math xmlns=\"http://www.w3.org/1998/Math/MathML\""));
    assert!(html.contains("log"));
    assert!(html.contains("Complete valid domain"));
    assert!(
        !serde_json::to_string(&data)
            .unwrap()
            .contains(root.path().to_str().unwrap())
    );
    let circles: Vec<_> = svg.lines().filter(|l| l.starts_with("<circle ")).collect();
    assert_eq!(circles.len(), 22);
    for (i, (panel, marks)) in [a, b].into_iter().zip(circles.chunks(11)).enumerate() {
        let (left, top, w, h) = common::plot(&data, i);
        let bounds: Vec<_> = panel["bounds"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        for (point, mark) in panel["points"].as_array().unwrap().iter().zip(marks) {
            let (x, y) = xy(point);
            let px = left + (x - bounds[0]) / (bounds[1] - bounds[0]) * w;
            let py = top + h - (y - bounds[2]) / (bounds[3] - bounds[2]) * h;
            assert!((attr(mark, "cx") - px).abs() < 1.0);
            assert!((attr(mark, "cy") - py).abs() < 1.0);
        }
    }
    assert!(
        svg.lines()
            .next()
            .unwrap()
            .contains("viewBox=\"0 0 960 1120\"")
    );
    let children: Vec<_> = svg
        .split("<svg ")
        .skip(2)
        .map(|s| s.split("</svg>").next().unwrap())
        .collect();
    assert_eq!(children.len(), 2);
    for (i, child) in children.iter().enumerate() {
        assert!(child.starts_with(&format!(
            "x=\"0\" y=\"{}\" width=\"960\" height=\"560\"",
            i * 560
        )));
        let background = child
            .find(
                "<rect x=\"0\" y=\"0\" width=\"960\" height=\"560\" opacity=\"1\" fill=\"#FFFFFF\"",
            )
            .unwrap();
        let background_end = background + child[background..].find("/>").unwrap() + 2;
        let heading = child.find("<g data-text=").unwrap();
        let plot = child.find("<line ").unwrap();
        assert!(background_end <= heading && heading < plot);
        assert!(child[heading..plot].contains(if i == 0 {
            "Intervals &lt;&amp;&gt;"
        } else {
            "Keys"
        }));
        let child_svg = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" {child}</svg>");
        let ticks: Vec<_> = common::texts(&child_svg)
            .into_iter()
            .filter(|(_, _, y, anchor)| *y == 482. && anchor == "middle")
            .map(|(text, _, _, _)| text)
            .collect();
        let expected: Vec<_> = (14..=24).map(|n| n.to_string()).collect();
        assert_eq!(ticks, expected);
    }
    assert!(
        common::texts(&svg)
            .iter()
            .any(|(s, _, _, _)| s == "Intervals <&>")
    );
    assert!(svg.matches("<polyline").count() >= 2);
    assert_eq!(success(root.path(), SHARED).0, data);
    let extended = SHARED.replace("[14,24]", "[14,33]");
    let (data, _, _) = success(root.path(), &extended);
    assert_eq!(data["panels"][0]["points"].as_array().unwrap().len(), 19);
    assert_eq!(data["panels"][1]["points"].as_array().unwrap().len(), 20);
    assert_eq!(
        xy(data["panels"][1]["points"]
            .as_array()
            .unwrap()
            .last()
            .unwrap())
        .0,
        33.
    );
    assert!((xy(&data["panels"][0]["points"][10]).1 - 70.67242686428197).abs() < 1e-10);
}

#[test]
fn generated_inline_shared_and_changed_data() {
    let root = setup();
    let chapter = fs::read_to_string(Path::new(EXAMPLE).join("README.md")).unwrap();
    let candidates: Vec<_> = chapter
        .split("```plotters\n")
        .skip(1)
        .filter_map(|part| part.split("```").next())
        .filter_map(|part| toml::from_str::<toml::Value>(part).ok().map(|v| (part, v)))
        .filter(|(_, v)| v.get("inline").is_some())
        .collect();
    assert_eq!(candidates.len(), 1);
    let (inline, request) = &candidates[0];
    assert!(request.get("inline").is_some());
    assert!(request.get("calculation").is_none());
    let document = request["inline"].as_str().unwrap();
    assert!(document.contains("next(frequency_hz)"));
    let moved = document.replace("source = \"data/c2.json\"", "source = \"../data/c2.json\"");
    assert_ne!(document, moved);
    fs::write(
        root.path().join("src/study/calculations/native.toml"),
        moved,
    )
    .unwrap();
    let viewport = "\n[x]\nrange=[14,24]\ntick-step=1\n";
    let inline_request = format!("{inline}{viewport}");
    let single = "calculation='calculations/native.toml'\ntype='line'\ny='column:interval'\n[equation]\nexpression='interval'";
    let (a, _, _) = success(root.path(), &inline_request);
    let (b, _, _) = success(root.path(), &format!("{single}{viewport}"));
    assert_eq!(a["panels"][0]["points"], b["panels"][0]["points"]);
    assert_eq!(a["panels"][0]["domain"], b["panels"][0]["domain"]);
    assert_eq!(a["panels"][0]["mathml"], b["panels"][0]["mathml"]);
    let (ideal, _, _) = success(
        root.path(),
        "calculation='calculations/ideal.toml'\ntype='line'\ny='column:interval'\n[equation]\nexpression='interval'",
    );
    assert_eq!(ideal["panels"][0]["points"].as_array().unwrap().len(), 128);
    let (pop, _, _) = success(
        root.path(),
        "calculation='calculations/population.toml'\ntype='line'\ny='column:rate'\n[equation]\nexpression='rate'",
    );
    let points = pop["panels"][0]["points"].as_array().unwrap();
    assert_eq!(points.len(), 2);
    assert_eq!(xy(&points[0]), (1., 1.));
    assert!((xy(&points[1]).1 - 2. / 3.).abs() < 1e-12);
    let path = root.path().join("src/study/data/c2.json");
    let mut raw: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let row = raw["series"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|r| r["partial"] == 18)
        .unwrap();
    row["frequency_hz"] = json!(row["frequency_hz"].as_f64().unwrap() * 1.00001);
    fs::write(path, serde_json::to_vec(&raw).unwrap()).unwrap();
    let (changed, _, _) = success(root.path(), &format!("{single}{viewport}"));
    assert_ne!(b["run_identity"], changed["run_identity"]);
    let before = b["panels"][0]["points"].as_array().unwrap();
    let after = changed["panels"][0]["points"].as_array().unwrap();
    let diffs: Vec<_> = before
        .iter()
        .zip(after)
        .filter(|(a, b)| a != b)
        .map(|(a, _)| xy(a).0)
        .collect();
    assert_eq!(diffs, vec![17., 18.]);
}

#[test]
fn explicit_geometry_order_and_invalid_keys() {
    let root = setup();
    let fence = "source='data/tonnetz.json'\nrecords=''\norder-by='vertex'\ntype='line-points'\nx='x'\ny='y'";
    let (data, svg, _) = success(root.path(), fence);
    let points = data["panels"][0]["points"].as_array().unwrap();
    assert_eq!(points.len(), 4);
    assert_eq!(xy(&points[1]).0, 0.5);
    assert_eq!(xy(&points[2]).0, 0.5);
    assert!(svg.contains("<polyline"));
    for raw in [
        r#"[{"vertex":1,"x":1,"y":0},{"vertex":1,"x":0,"y":1}]"#,
        r#"[{"vertex":1.0,"x":1,"y":0}]"#,
        r#"[{"vertex":1,"x":1,"y":"bad"}]"#,
        r#"[{"vertex":1,"x":1}]"#,
    ] {
        let fresh = setup();
        fs::write(fresh.path().join("src/study/data/tonnetz.json"), raw).unwrap();
        let out = run(fresh.path(), fence);
        assert!(!out.status.success(), "{raw}");
        assert!(!fresh.path().join("src/study/plots").exists());
    }
}

#[test]
fn invalid_modes_paths_and_hidden_values_write_nothing() {
    for fence in [
        "source='data/c2.json'\ncalculation='calculations/harmonics.toml'\ntype='line'\ny='column:interval'",
        "calculation='/etc/passwd'\ntype='line'\ny='column:interval'",
        "calculation='https://example.invalid/x'\ntype='line'\ny='column:interval'",
        "calculation='../../../outside'\ntype='line'\ny='column:interval'",
        "inline='schema = ['\ntype='line'\ny='column:x'",
        "calculation='calculations/harmonics.toml'\ntype='line'\ny='column:interval'\n[equation]\nexpression='other'",
        "calculation='calculations/harmonics.toml'\ntype='line'\ny='column:interval'\nunknown=true",
        "calculation='calculations/harmonics.toml'\ntype='line'\ny='column:interval'\n[x]\nrange=[100,120]\ntick-step=0",
        "calculation='calculations/harmonics.toml'\ntype='line'\ny='column:interval'\n[x]\nrange=[20,10]",
        "calculation='calculations/harmonics.toml'\ntype='line'\ny='column:interval'\n[x]\nrange=[100,120]",
        "calculation='calculations/harmonics.toml'\ntype='line'\ny='column:interval'\n[x]\nrange=[0,9999]\ntick-step=1",
        "calculation='calculations/harmonics.toml'\nlayout='vertical'\ntype='line'\n[[panel]]\ntype='line'\ny='column:interval'",
    ] {
        let root = setup();
        let out = run(root.path(), fence);
        assert!(!out.status.success(), "{fence}");
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).contains("Study, line 1"));
        assert!(!root.path().join("src/study/plots").exists());
    }
    let root = setup();
    let path = root.path().join("src/study/data/c2.json");
    let mut raw: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    raw["series"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|r| r["partial"] == 33)
        .unwrap()["frequency_hz"] = json!("bad");
    fs::write(path, serde_json::to_vec(&raw).unwrap()).unwrap();
    let out = run(root.path(), SHARED);
    assert!(!out.status.success());
    assert!(!root.path().join("src/study/plots").exists());
}

#[test]
fn ordering_key_controls_connected_geometry_even_when_x_reverses() {
    let root = setup();
    fs::write(root.path().join("src/study/data/tonnetz.json"),
        r#"[{"v":3,"x":0.5,"y":2},{"v":1,"x":1.5,"y":0},{"v":4,"x":0,"y":3},{"v":2,"x":0.5,"y":1}]"#).unwrap();
    let (data, svg, _) = success(
        root.path(),
        "source='data/tonnetz.json'\nrecords=''\norder-by='v'\ntype='line-points'\nx='x'\ny='y'",
    );
    let points = data["panels"][0]["points"].as_array().unwrap();
    assert_eq!(
        points.iter().map(xy).collect::<Vec<_>>(),
        vec![(1.5, 0.), (0.5, 1.), (0.5, 2.), (0., 3.)]
    );
    let line = svg.lines().rfind(|l| l.starts_with("<polyline")).unwrap();
    let coordinates = line
        .split_once("points=\"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    let pixels: Vec<(f64, f64)> = coordinates
        .split_whitespace()
        .map(|p| {
            let (x, y) = p.split_once(',').unwrap();
            (x.parse().unwrap(), y.parse().unwrap())
        })
        .collect();
    assert_eq!(pixels.len(), 4);
    assert!(pixels[0].0 > pixels[1].0);
    assert_eq!(pixels[1].0, pixels[2].0);
    assert!(pixels[2].0 > pixels[3].0);
}

#[cfg(unix)]
#[test]
fn computed_document_and_data_cannot_follow_escaping_symlinks() {
    use std::os::unix::fs::symlink;
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("data.json"), b"[]").unwrap();
    fs::write(outside.path().join("doc.toml"), b"schema=1").unwrap();
    for doc in [false, true] {
        let root = setup();
        let dir = root.path().join("src/study");
        let fence = if doc {
            symlink(outside.path().join("doc.toml"), dir.join("escape.toml")).unwrap();
            "calculation='escape.toml'\ntype='line'\ny='column:interval'"
        } else {
            symlink(outside.path().join("data.json"), dir.join("escape.json")).unwrap();
            fs::write(dir.join("doc.toml"),"schema=1\nid='escape'\n[data]\nsource='escape.json'\nrecords=''\norder-by='n'\n[symbols]\nn='n'\n[derive.twice]\nexpression='n * 2'\ndescription='Twice'\n").unwrap();
            "calculation='doc.toml'\ntype='line'\ny='column:twice'"
        };
        let out = run(root.path(), fence);
        assert!(!out.status.success());
        assert!(!dir.join("plots").exists());
    }
}

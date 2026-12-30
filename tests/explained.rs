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
precision = 2
[[panel]]
title = "Intervals"
type = "line-points"
y = "column:interval"
[panel.equation]
expression = "interval"
[[panel.reference]]
parameter = "threshold"
label = "{param:threshold} cents"
[[panel.annotate]]
selection = "first-below"
label = "{first} and {next:partial}: {result:interval}"
[[panel]]
title = "Keys"
type = "line-points"
[panel.y]
value = "field:midi.number"
tick-labels = "field:midi.name"
[[panel.annotate]]
selection = "first-repeated-key"
highlight = "pair"
shade = "row"
label = "{first} and {next:partial} share {field:midi.name}"
"#;

fn setup() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    let dest = root.path().join("src/study");
    fs::create_dir_all(dest.join("calculations")).unwrap();
    fs::create_dir_all(dest.join("data")).unwrap();
    for file in [
        "harmonics.toml",
        "ideal.toml",
        "ideal-next.toml",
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
            json!({"allow-source-writes":true,"assets":"plots","variants":{"near":{"threshold":95},"narrow":{"threshold":90},"rounding":{"threshold":98.953},"fast":{"scale":2},"bad":{"missing":1}}}),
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

fn first(data: &Value, panel: usize) -> f64 {
    data["panels"][panel]["annotations"][0]["endpoints"][0][0]
        .as_f64()
        .unwrap()
}

#[test]
fn thresholds_replay_precision_and_global_pairs() {
    let root = setup();
    let (base, _, _) = success(root.path(), SHARED);
    assert_eq!(first(&base, 0), 17.0);
    assert_eq!(first(&base, 1), 22.0);
    assert_eq!(base["panels"][1]["annotations"][0]["endpoints"][1][0], 23.0);
    assert!(
        base["panels"][1]["annotations"][0]["label"]
            .as_str()
            .unwrap()
            .contains("F♯6")
    );
    for (variant, expected, threshold) in [
        ("near", 18., 95.),
        ("narrow", 19., 90.),
        ("rounding", 18., 98.953),
    ] {
        let (data, _, html) = success(root.path(), &format!("variant = \"{variant}\"\n{SHARED}"));
        assert_eq!(first(&data, 0), expected);
        assert_eq!(first(&data, 1), 22.);
        assert_eq!(
            data["panels"][0]["references"][0]["value"]
                .as_f64()
                .unwrap(),
            threshold
        );
        assert!(html.contains("Definition of interval"));
        assert_eq!(data["panels"][0]["mathml"], base["panels"][0]["mathml"]);
    }
    for precision in [0, 2, 15] {
        let request = SHARED.replace("precision = 2", &format!("precision = {precision}"));
        let (data, _, _) = success(root.path(), &format!("variant = \"rounding\"\n{request}"));
        let (round, _, _) = success(root.path(), &format!("variant = \"rounding\"\n{SHARED}"));
        assert_eq!(data["panels"][0]["points"], round["panels"][0]["points"]);
        assert_eq!(first(&data, 0), 18.);
        if precision == 2 {
            assert_eq!(data["panels"][0]["display_values"][16], "98.95");
            assert!(data["panels"][0]["points"][16][1].as_f64().unwrap() > 98.953);
        }
    }
    let (again, _, _) = success(root.path(), SHARED);
    assert_eq!(again, base);
    for request in [
        SHARED.replace("precision = 2", "precision = 16"),
        format!("variant = \"missing\"\n{SHARED}"),
        format!("variant = \"bad\"\n{SHARED}"),
        SHARED.replace("first-below", "missing"),
    ] {
        let other = setup();
        assert!(!run(other.path(), &request).status.success());
        assert!(!other.path().join("src/study/plots").exists());
    }
    let file = root.path().join("src/study/calculations/harmonics.toml");
    let text = fs::read_to_string(&file)
        .unwrap()
        .replace("threshold = 100", "threshold = 90");
    fs::write(file, text).unwrap();
    let (edited, _, _) = success(root.path(), SHARED);
    assert_eq!(first(&edited, 0), 19.);
    assert_eq!(edited["panels"][0]["references"][0]["value"], 90.);
}

#[test]
fn clipping_and_svg_geometry_follow_global_answers() {
    let root = setup();
    let (full, full_svg, _) = success(root.path(), SHARED);
    let panel = &full["panels"][0];
    let bounds: Vec<_> = panel["bounds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    let (x, y) = xy(&panel["annotations"][0]["endpoints"][0]);
    let mark = full_svg
        .lines()
        .find(|s| s.starts_with("<circle ") && s.contains("fill=\"none\""))
        .unwrap();
    assert!(
        (attr(mark, "cx") - (123. + (x - bounds[0]) / (bounds[1] - bounds[0]) * 798.)).abs() < 1.
    );
    assert!(
        (attr(mark, "cy") - (471. - (y - bounds[2]) / (bounds[3] - bounds[2]) * 443.)).abs() < 1.
    );
    let request = format!("{SHARED}\n[x]\nrange=[20,24]\ntick-step=1");
    let (zoom, svg, html) = success(root.path(), &request);
    assert_eq!(zoom["panels"][0]["annotations"][0]["status"], "clipped");
    assert_eq!(zoom["panels"][1]["annotations"][0]["status"], "visible");
    assert_eq!(first(&zoom, 0), 17.);
    assert!(html.contains("clipped"));
    assert_eq!(
        zoom["panels"][0]["points"][4],
        full["panels"][0]["points"][23]
    );
    let marks: Vec<_> = svg
        .lines()
        .filter(|s| s.starts_with("<circle ") && s.contains("fill=\"none\""))
        .collect();
    assert_eq!(marks.len(), 2);
    let p = &zoom["panels"][1];
    let b: Vec<_> = p["bounds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    for (mark, point) in marks
        .iter()
        .zip(p["annotations"][0]["endpoints"].as_array().unwrap())
    {
        let (x, y) = xy(point);
        let px = 123. + (x - b[0]) / (b[1] - b[0]) * 798.;
        let py = 471. - (y - b[2]) / (b[3] - b[2]) * 443.;
        assert!((attr(mark, "cx") - px).abs() < 1.);
        assert!((attr(mark, "cy") - py).abs() < 1.);
    }
    let p = &zoom["panels"][0];
    let b: Vec<_> = p["bounds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    let py = 471. - (100. - b[2]) / (b[3] - b[2]) * 443.;
    let reference = svg
        .lines()
        .filter(|s| {
            s.starts_with("<polyline ")
                && s.contains("stroke=\"#000000\"")
                && s.contains("stroke-width=\"1\"")
                && s.contains("points=")
        })
        .filter(|s| {
            s.split("points=\"").nth(1).is_some_and(|p| {
                let coords: Vec<_> = p
                    .split_whitespace()
                    .filter_map(|x| x.split(',').nth(1)?.parse::<f64>().ok())
                    .collect();
                coords.len() == 2 && (coords[0] - py).abs() < 1. && (coords[1] - py).abs() < 1.
            })
        })
        .count();
    assert!(reference >= 10, "reference segments {reference}");
    let (cut, svg, html) = success(root.path(), &format!("{SHARED}\n[x]\nrange=[14,22]"));
    let a = &cut["panels"][1]["annotations"][0];
    assert_eq!(a["status"], "clipped");
    assert_eq!(a["endpoints"][1][0], 23.);
    assert!(html.contains("clipped"));
    assert!(!svg.contains("stroke-width=\"24\""));
    let (outside, svg, _) = success(root.path(), &format!("{SHARED}\n[x]\nrange=[14,20]"));
    assert_eq!(outside["panels"][1]["annotations"][0]["status"], "clipped");
    assert_eq!(
        outside["panels"][1]["annotations"][0]["endpoints"][0][0],
        22.
    );
    assert!(!svg.contains("stroke-width=\"24\""));
    let shade = full_svg
        .lines()
        .find(|s| s.starts_with("<polyline ") && s.contains("stroke-width=\"24\""))
        .unwrap();
    let panel = &full["panels"][1];
    let b: Vec<_> = panel["bounds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    let points: Vec<_> = shade
        .split("points=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .split_whitespace()
        .map(|p| {
            let (x, y) = p.split_once(',').unwrap();
            (x.parse::<f64>().unwrap(), y.parse::<f64>().unwrap())
        })
        .collect();
    for ((px, py), endpoint) in points
        .iter()
        .zip(panel["annotations"][0]["endpoints"].as_array().unwrap())
    {
        let (x, y) = xy(endpoint);
        assert!((px - (123. + (x - b[0]) / (b[1] - b[0]) * 798.)).abs() < 1.);
        assert!((py - (471. - (y - b[2]) / (b[3] - b[2]) * 443.)).abs() < 1.);
    }
    assert_eq!(points.len(), 2);
}

#[test]
fn labels_are_closed_and_full_series_tick_names_are_checked() {
    let root = setup();
    let request=SHARED.replace("{first} and {next:partial}: {result:interval}",
        "{{literal}} <script> {param:threshold} {first} {field:partial} {next:partial} {result:interval}");
    let (_, _, html) = success(root.path(), &request);
    assert!(html.contains("&lt;script&gt;"));
    assert!(html.contains("&#123;literal&#125;"));
    assert!(html.contains("cents"));
    for token in [
        "{bad}",
        "{first:.2}",
        "{param:threshold:.2}",
        "{first + 1}",
        "{field:{x}}",
        "{",
        "}",
    ] {
        let request = SHARED.replace("{first} and {next:partial}: {result:interval}", token);
        assert!(!run(root.path(), &request).status.success(), "{token}");
    }
    let path = root.path().join("src/study/data/c2.json");
    let mut data: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let rows = data["series"].as_array_mut().unwrap();
    let row = rows.iter_mut().find(|r| r["partial"] == 23).unwrap();
    row["midi"]["name"] = json!("different spelling");
    fs::write(path, serde_json::to_vec(&data).unwrap()).unwrap();
    let out = run(root.path(), &format!("{SHARED}\n[x]\nrange=[14,18]"));
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("conflicting tick labels"));
}

#[test]
fn data_dependence_and_other_domains() {
    let root = setup();
    let full = SHARED.replace("precision = 2", "precision = 15");
    let (before, _, _) = success(root.path(), &full);
    let path = root.path().join("src/study/data/c2.json");
    let mut data: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let row = data["series"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|r| r["partial"] == 18)
        .unwrap();
    row["frequency_hz"] = json!(row["frequency_hz"].as_f64().unwrap() * 1.0001);
    fs::write(path, serde_json::to_vec(&data).unwrap()).unwrap();
    let (after, _, _) = success(root.path(), &full);
    let a = before["panels"][0]["points"].as_array().unwrap();
    let b = after["panels"][0]["points"].as_array().unwrap();
    let changed: Vec<_> = a
        .iter()
        .zip(b)
        .filter(|(x, y)| x != y)
        .map(|(x, _)| x[0].as_f64().unwrap())
        .collect();
    assert_eq!(changed, vec![17., 18.]);
    assert_eq!(before["panels"][1]["points"], after["panels"][1]["points"]);
    for (file, n) in [("ideal.toml", 128), ("ideal-next.toml", 127)] {
        let (d, _, _) = success(
            root.path(),
            &format!("calculation=\"calculations/{file}\"\ntype=\"line\"\ny=\"column:interval\""),
        );
        assert_eq!(d["panels"][0]["points"].as_array().unwrap().len(), n);
    }
    let pop = r#"calculation="calculations/population.toml"
type="line-points"
y="column:rate"
[[reference]]
parameter="threshold"
[[annotate]]
selection="slow"
label="Sample {first}"
"#;
    let (d, _, _) = success(root.path(), pop);
    assert_eq!(first(&d, 0), 2.);
    assert!((xy(&d["panels"][0]["points"][0]).1 - 1.).abs() < 1e-12);
    assert!((xy(&d["panels"][0]["points"][1]).1 - 2. / 3.).abs() < 1e-12);
    let (d, _, html) = success(root.path(), &format!("variant=\"fast\"\n{pop}"));
    assert_eq!(d["panels"][0]["annotations"][0]["status"], "no-match");
    assert!(html.contains("no-match"));
}

#[test]
fn irregular_successors_and_invalid_pairs() {
    let root = setup();
    let dir = root.path().join("src/study/calculations");
    let original = fs::read_to_string(dir.join("population.toml")).unwrap();
    let irregular = original
        .replace("step = 1", "")
        .replace("rate < threshold", "sample == 2");
    fs::write(dir.join("irregular.toml"), &irregular).unwrap();
    fs::write(dir.join("population.json"),r#"[{"sample":9,"day":4,"count":80},{"sample":2,"day":0,"count":10},{"sample":5,"day":1,"count":20}]"#).unwrap();
    let request = r#"calculation="calculations/irregular.toml"
type="line-points"
y="field:count"
[[annotate]]
selection="slow"
highlight="pair"
label="{first} to {next:sample}"
"#;
    let (data, _, html) = success(root.path(), request);
    let endpoints = &data["panels"][0]["annotations"][0]["endpoints"];
    assert_eq!(xy(&endpoints[0]), (2., 10.));
    assert_eq!(xy(&endpoints[1]), (5., 20.));
    assert!(html.contains("2 to 5"));
    for (document, request) in [
        (
            irregular.replace("[parameters]", "step = 1\n[parameters]"),
            request.to_owned(),
        ),
        (
            irregular.replace("sample == 2", "sample == 9"),
            request.to_owned(),
        ),
        (
            irregular.replace("sample == 2", "sample == 5"),
            request.replace("field:count", "column:rate"),
        ),
        (irregular.clone(), format!("{request}shade=\"row\"\n")),
    ] {
        fs::write(dir.join("irregular.toml"), document).unwrap();
        let out = run(root.path(), &request);
        assert!(!out.status.success(), "{request}");
    }
}

#[test]
fn labelled_ticks_are_at_numeric_positions_and_templates_validate_no_match() {
    let root = setup();
    let (data, svg, _) = success(root.path(), SHARED);
    let panel = &data["panels"][1];
    let bounds: Vec<_> = panel["bounds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    let second = svg
        .split("<svg ")
        .skip(2)
        .nth(1)
        .unwrap()
        .split("</svg>")
        .next()
        .unwrap();
    let ticks = panel["y_ticks"].as_array().unwrap();
    let mut checked = 0;
    for tick in ticks {
        let y = tick[0].as_f64().unwrap();
        let label = tick[1].as_str().unwrap();
        let lines: Vec<_> = second.lines().collect();
        if let Some(i) = lines.iter().position(|s| *s == label) {
            let line = lines[i - 1];
            let expected = 471. - (y - bounds[2]) / (bounds[3] - bounds[2]) * 443.;
            assert!((attr(line, "y") - expected).abs() < 2., "{label} {line}");
            checked += 1;
        }
    }
    assert!(checked > 0);
    let request = r#"variant="fast"
calculation="calculations/population.toml"
type="line"
y="column:rate"
[[annotate]]
selection="slow"
label="{unknown}"
"#;
    assert!(!run(root.path(), request).status.success());
    let request = request.replace("{unknown}", "{first} {next:sample}");
    let (data, _, _) = success(root.path(), &request);
    assert_eq!(data["panels"][0]["annotations"][0]["status"], "no-match");
}

#[test]
fn no_match_checks_bindings_without_requiring_selected_coordinates() {
    let root = setup();
    let dir = root.path().join("src/study/calculations");
    let doc = r#"schema=1
id="single"
[domain]
variable="n"
start=1
end=1
step=1
[symbols]
n="n"
y="y"
[derive.y]
expression="next(n)"
description="Next coordinate"
[select.none]
symbol="n_s"
first="n < 0"
[select.one]
symbol="n_o"
first="n == 1"
"#;
    fs::write(dir.join("single.toml"), doc).unwrap();
    let fence = r#"calculation="calculations/single.toml"
type="line"
y="field:n"
[[annotate]]
selection="none"
label="{result:y} {field:n} {next:n} {param:missing}"
"#;
    let out = run(root.path(), fence);
    assert!(!out.status.success());
    for token in [
        "{result:typo}",
        "{field:typo}",
        "{next:typo}",
        "{param:typo}",
    ] {
        let request = fence.replace("{result:y} {field:n} {next:n} {param:missing}", token);
        assert!(!run(root.path(), &request).status.success(), "{token}");
    }
    let request = fence.replace(" {param:missing}", "");
    let (data, _, _) = success(root.path(), &request);
    assert_eq!(data["panels"][0]["annotations"][0]["status"], "no-match");
    let matched = request
        .replace("selection=\"none\"", "selection=\"one\"")
        .replace("{result:y} {field:n} {next:n}", "{result:y}");
    let out = run(root.path(), &matched);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("unavailable coordinate"));
    let path = dir.join("population.json");
    let mut rows: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    rows[0]["extra"] = json!("present later");
    fs::write(path, serde_json::to_vec(&rows).unwrap()).unwrap();
    let sparse = r#"variant="fast"
calculation="calculations/population.toml"
type="line"
y="column:rate"
[[annotate]]
selection="slow"
label="{field:extra} {next:extra}"
"#;
    let (data, _, _) = success(root.path(), sparse);
    assert_eq!(data["panels"][0]["annotations"][0]["status"], "no-match");
}

#[test]
fn emitted_tables_use_published_precision() {
    let root = setup();
    for (precision, display) in [(0, "99"), (2, "98.95"), (15, "98.954592230367936")] {
        let request = format!(
            "variant=\"rounding\"\n{}",
            SHARED.replace("precision = 2", &format!("precision = {precision}"))
        );
        let (data, _, html) = success(root.path(), &request);
        assert!(
            html.contains(&format!("<tr><td>17</td><td>{display}</td></tr>")),
            "{precision}: {:?}",
            html.lines().find(|l| l.contains("<tr><td>17</td>"))
        );
        assert_eq!(
            data["panels"][0]["points"][16][1].as_f64().unwrap(),
            98.95459223036794
        );
        assert_eq!(first(&data, 0), 18.);
    }
}

#[test]
fn variants_are_independent_in_one_host_invocation() {
    let root = setup();
    let requests = [
        format!("variant=\"narrow\"\n{SHARED}"),
        SHARED.to_owned(),
        format!("variant=\"rounding\"\n{SHARED}"),
        format!("variant=\"narrow\"\n{SHARED}"),
    ];
    let fence = requests.join("\n```\n```plotters\n");
    let out = run(root.path(), &fence);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let book: Value = serde_json::from_slice(&out.stdout).unwrap();
    let html = book["items"][0]["Chapter"]["content"].as_str().unwrap();
    let names: Vec<_> = html
        .split("href=\"plots/")
        .skip(1)
        .map(|s| s.split('"').next().unwrap())
        .filter(|s| s.ends_with(".svg"))
        .collect();
    assert_eq!(names.len(), 4);
    let mut identities = Vec::new();
    for (name, (expected, threshold)) in names.iter().zip(
        [19., 17., 18., 19.]
            .into_iter()
            .zip([90., 100., 98.953, 90.]),
    ) {
        let data: Value = serde_json::from_slice(
            &fs::read(
                root.path()
                    .join("src/study/plots")
                    .join(name.replace(".svg", ".json")),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(first(&data, 0), expected);
        assert_eq!(first(&data, 1), 22.);
        assert_eq!(
            data["panels"][0]["references"][0]["value"]
                .as_f64()
                .unwrap(),
            threshold
        );
        identities.push(*name);
    }
    assert_eq!(identities[0], identities[3]);
}

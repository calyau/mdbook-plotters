use mdbook_preprocessor::{
    PreprocessorContext,
    book::{Book, Chapter},
    config::Config,
};
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};
use tempfile::TempDir;

const FIXTURE: &[u8] = include_bytes!("../examples/raw-scatter/src/study/data/c2.json");
const FENCE: &str = "```plotters\nsource = \"data.json\"\nrecords = \"series\"\ntype = \"scatter\"\nx = \"partial\"\ny = \"deviation_cents\"\n```\n";

fn setup() -> TempDir {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("src/study")).unwrap();
    fs::write(root.path().join("src/study/data.json"), FIXTURE).unwrap();
    root
}

fn run(root: &Path, content: &str, writes: bool, dirs: &[&str]) -> Output {
    let mut config = Config::default();
    config
        .set(
            "preprocessor.plotters",
            json!({
                "allow-source-writes": writes, "assets": "plots", "data-dirs": dirs
            }),
        )
        .unwrap();
    let ctx = PreprocessorContext::new(root.to_owned(), config, "html".into());
    let book = Book::new_with_items(vec![
        Chapter::new("Study", content.into(), "study/README.md", vec![]).into(),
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

fn only_file(dir: &Path, extension: &str) -> PathBuf {
    let paths: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == extension))
        .collect();
    assert_eq!(paths.len(), 1);
    paths[0].clone()
}

fn attr(s: &str, key: &str) -> f64 {
    s.split_once(&format!("{key}=\""))
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

#[test]
fn full_projection_matches_svg_and_source() {
    let root = setup();
    let result = run(root.path(), FENCE, true, &[]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let dir = root.path().join("src/study/plots");
    let data: Value = serde_json::from_slice(&fs::read(only_file(&dir, "json")).unwrap()).unwrap();
    let source: Value = serde_json::from_slice(FIXTURE).unwrap();
    let mut expected: Vec<_> = source["series"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["partial"].as_i64().unwrap(),
                r["deviation_cents"].as_f64().unwrap(),
            )
        })
        .collect();
    expected.sort_by_key(|p| p.0);
    let projected: Vec<(i64, f64)> = serde_json::from_value(data["points"].clone()).unwrap();
    assert_eq!(projected, expected);
    assert_eq!(projected.len(), 33);
    let svg = fs::read_to_string(only_file(&dir, "svg")).unwrap();
    let lines: Vec<_> = svg.lines().collect();
    let y_ticks: Vec<_> = lines
        .windows(2)
        .filter(|l| l[0].starts_with("<text x=\"113\"") && l[0].contains("text-anchor=\"end\""))
        .map(|l| l[1])
        .collect();
    assert!(y_ticks.len() >= 2);
    assert_eq!(
        y_ticks.len(),
        y_ticks
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len()
    );
    let circles: Vec<_> = svg.lines().filter(|l| l.starts_with("<circle ")).collect();
    assert_eq!(circles.len(), expected.len());
    let b = data["bounds"].as_array().unwrap();
    let (xl, xh, yl, yh) = (
        b[0].as_f64().unwrap(),
        b[1].as_f64().unwrap(),
        b[2].as_f64().unwrap(),
        b[3].as_f64().unwrap(),
    );
    // Fixed layout: chart area x=123..921 and y=28..471.
    for ((x, y), circle) in expected.iter().zip(circles) {
        let px = 123.0 + (*x as f64 - xl) / (xh - xl) * 798.0;
        let py = 471.0 - (y - yl) / (yh - yl) * 443.0;
        assert!(
            (attr(circle, "cx") - px).abs() < 1.0,
            "{circle} expected {px}"
        );
        assert!(
            (attr(circle, "cy") - py).abs() < 1.0,
            "{circle} expected {py}"
        );
    }
    let book: Value = serde_json::from_slice(&result.stdout).unwrap();
    let html = book["items"][0]["Chapter"]["content"].as_str().unwrap();
    for (x, y) in expected {
        assert!(html.contains(&format!("<tr><td>{x}</td><td>{y}</td></tr>")));
    }
    assert!(run(root.path(), FENCE, true, &[]).status.success());
}

#[test]
fn order_and_edit_change_identity_as_expected() {
    let root = setup();
    assert!(run(root.path(), FENCE, true, &[]).status.success());
    let dir = root.path().join("src/study/plots");
    let first = fs::read_to_string(only_file(&dir, "svg")).unwrap();
    let mut value: Value = serde_json::from_slice(FIXTURE).unwrap();
    value["series"].as_array_mut().unwrap().reverse();
    fs::write(
        root.path().join("src/study/data.json"),
        serde_json::to_vec(&value).unwrap(),
    )
    .unwrap();
    assert!(run(root.path(), FENCE, true, &[]).status.success());
    let svgs: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "svg"))
        .collect();
    assert_eq!(svgs.len(), 2);
    assert!(svgs.iter().all(|p| fs::read_to_string(p).unwrap() == first));
    value["series"][0]["deviation_cents"] = json!(-45.0);
    fs::write(
        root.path().join("src/study/data.json"),
        serde_json::to_vec(&value).unwrap(),
    )
    .unwrap();
    assert!(run(root.path(), FENCE, true, &[]).status.success());
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 9);
    let mut original: Value = serde_json::from_slice(FIXTURE).unwrap();
    original["series"][32]["deviation_cents"] = json!(-45.0);
    assert_eq!(
        value["series"][0]["partial"],
        original["series"][32]["partial"]
    );
    value["series"].as_array_mut().unwrap().reverse();
    assert_eq!(value, original);
}

#[test]
fn rejects_invalid_inputs_without_writing_any_figures() {
    for data in [
        r#"{"series":[]}"#,
        r#"{"series":[{"partial":2.0,"deviation_cents":1}]}"#,
        r#"{"series":[{"partial":2,"deviation_cents":1},{"partial":2,"deviation_cents":2}]}"#,
        r#"{"series":[{"partial":1,"deviation_cents":1},{"partial":2,"deviation_cents":"bad"}]}"#,
        r#"{"series":[{"partial":1,"deviation_cents":1,"deviation_cents":2}]}"#,
        r#"{"series":[{"partial":1,"deviation_cents":1e999}]}"#,
    ] {
        let root = setup();
        fs::write(root.path().join("src/study/data.json"), data).unwrap();
        let result = run(root.path(), FENCE, true, &[]);
        assert!(!result.status.success(), "{data}");
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8_lossy(&result.stderr).contains("Study, line 1"));
        assert!(!root.path().join("src/study/plots").exists());
    }
    let root = setup();
    let invalid = format!("{FENCE}\n{}", FENCE.replace("scatter", "unknown"));
    assert!(!run(root.path(), &invalid, true, &[]).status.success());
    assert!(!root.path().join("src/study/plots").exists());
    assert!(!run(root.path(), FENCE, false, &[]).status.success());
    assert!(
        !run(
            root.path(),
            &FENCE.replace("type = ", "extra = "),
            true,
            &[]
        )
        .status
        .success()
    );
}

#[test]
fn paths_and_unowned_assets() {
    let root = setup();
    fs::create_dir(root.path().join("private")).unwrap();
    fs::write(root.path().join("private/data.json"), FIXTURE).unwrap();
    let private = FENCE.replace("data.json", "../../private/data.json");
    assert!(!run(root.path(), &private, true, &[]).status.success());
    assert!(
        run(root.path(), &private, true, &["private"])
            .status
            .success()
    );
    for path in ["/etc/passwd", "https://example.com/x", "../../../outside"] {
        assert!(
            !run(root.path(), &FENCE.replace("data.json", path), true, &[])
                .status
                .success()
        );
    }
    let dir = root.path().join("src/study/plots");
    let svg = only_file(&dir, "svg");
    fs::remove_file(svg.with_extension("owner")).unwrap();
    assert!(
        !run(root.path(), &private, true, &["private"])
            .status
            .success()
    );
    assert!(svg.exists());
}

#[cfg(unix)]
#[test]
fn rejects_symlink_escape_and_write_component() {
    use std::os::unix::fs::symlink;
    let root = setup();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("data.json"), FIXTURE).unwrap();
    symlink(
        outside.path().join("data.json"),
        root.path().join("src/study/link.json"),
    )
    .unwrap();
    assert!(
        !run(
            root.path(),
            &FENCE.replace("data.json", "link.json"),
            true,
            &[]
        )
        .status
        .success()
    );
    symlink(outside.path(), root.path().join("src/study/plots")).unwrap();
    assert!(!run(root.path(), FENCE, true, &[]).status.success());
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 1);
}

#[test]
fn probes_are_quiet_and_protocol_failure_is_empty() {
    for (renderer, success) in [("html", true), ("epub", false)] {
        let out = Command::new(env!("CARGO_BIN_EXE_mdbook-plotters"))
            .args(["supports", renderer])
            .output()
            .unwrap();
        assert_eq!(out.status.success(), success);
        assert!(out.stdout.is_empty() && out.stderr.is_empty());
    }
    let mut child = Command::new(env!("CARGO_BIN_EXE_mdbook-plotters"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.as_mut().unwrap().write_all(b"[{},{}]").unwrap();
    drop(child.stdin.take());
    let out = child.wait_with_output().unwrap();
    assert!(!out.status.success() && out.stdout.is_empty() && !out.stderr.is_empty());
}

#[test]
fn bounds_reads_and_renders_generic_numbers() {
    let root = setup();
    fs::write(
        root.path().join("src/study/data.json"),
        vec![b' '; 1_048_577],
    )
    .unwrap();
    assert!(!run(root.path(), FENCE, true, &[]).status.success());
    for numbers in [
        r#"{"series":[{"partial":-2,"deviation_cents":-1e100},{"partial":3,"deviation_cents":2e100}]}"#,
        r#"{"series":[{"partial":-2,"deviation_cents":-1e-100},{"partial":3,"deviation_cents":2e-100}]}"#,
        r#"{"series":[{"partial":1,"deviation_cents":7}]}"#,
    ] {
        let fresh = setup();
        fs::write(fresh.path().join("src/study/data.json"), numbers).unwrap();
        let out = run(fresh.path(), FENCE, true, &[]);
        assert!(
            out.status.success(),
            "{numbers}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn different_roots_produce_identical_assets() {
    let a = setup();
    let b = setup();
    for root in [&a, &b] {
        assert!(run(root.path(), FENCE, true, &[]).status.success());
    }
    let da = a.path().join("src/study/plots");
    let db = b.path().join("src/study/plots");
    for ext in ["svg", "json", "owner"] {
        let pa = only_file(&da, ext);
        let pb = only_file(&db, ext);
        assert_eq!(pa.file_name(), pb.file_name());
        assert_eq!(fs::read(pa).unwrap(), fs::read(pb).unwrap());
    }
}

#[test]
fn labels_and_text_are_escaped_without_directives() {
    let root = setup();
    let fence = FENCE
        .replace(
            r#"x = "partial""#,
            r#"x = { field = "partial", label = "A & B" }"#,
        )
        .replace(
            "\n```\n",
            "\ncaption = '<script>{{#include secret}}'\n```\n",
        );
    let out = run(root.path(), &fence, true, &[]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let book: Value = serde_json::from_slice(&out.stdout).unwrap();
    let html = book["items"][0]["Chapter"]["content"].as_str().unwrap();
    assert!(html.contains("A &amp; B"));
    assert!(html.contains("&lt;script&gt;&#123;&#123;#include secret&#125;&#125;"));
    assert!(!html.contains("{{#"));
}

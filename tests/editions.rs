use mdbook_preprocessor::{
    PreprocessorContext,
    book::{Book, Chapter},
    config::Config,
};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

const DATA: &[u8] = include_bytes!("../examples/raw-scatter/src/study/data/c2.json");
const FENCE: &str = "~~~plotters\nsource='data.json'\nrecords='series'\ntype='scatter'\nx='partial'\ny='deviation_cents'\n~~~\n";

fn setup() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("src/study")).unwrap();
    fs::write(root.path().join("src/study/data.json"), DATA).unwrap();
    root
}

fn run(root: &Path, edition: &str, content: &str, version: &str) -> Output {
    let mut config = Config::default();
    config
        .set(
            "preprocessor.plotters",
            json!({"allow-source-writes":true,"assets":"plots",
        "theme-file":"themes.toml"}),
        )
        .unwrap();
    let mut ctx = PreprocessorContext::new(root.into(), config, edition.into());
    ctx.mdbook_version = version.into();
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

fn files(root: &Path, extension: &str) -> Vec<PathBuf> {
    let dir = root.join("src/study/plots");
    fs::read_dir(dir)
        .unwrap()
        .map(|v| v.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == extension))
        .collect()
}

fn themes(root: &Path, scale: u32, width: u32, height: u32) {
    fs::write(
        root.join("themes.toml"),
        format!("[themes.test]\nwidth={width}\npanel-height={height}\npng-scale={scale}\n"),
    )
    .unwrap();
}

#[test]
fn editions_reuse_and_rasterize_the_same_projection() {
    for scale in [1, 2, 4] {
        let root = setup();
        themes(root.path(), scale, 960, 560);
        let fence = format!(
            "{}\n",
            FENCE.replace("type='scatter'", "theme='test'\ntype='scatter'")
        );
        for edition in ["epub", "html", "html", "epub"] {
            let out = run(root.path(), edition, &fence, "0.5.4");
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            let book: Value = serde_json::from_slice(&out.stdout).unwrap();
            let text = book["items"][0]["Chapter"]["content"].as_str().unwrap();
            if edition == "epub" {
                assert!(
                    text.contains(".png\"")
                        && !text.contains("<details")
                        && !text.contains(".json\"")
                );
            } else {
                assert!(text.contains(".svg\"") && text.contains("Plotted coordinates"));
            }
        }
        let pngs = files(root.path(), "png");
        assert_eq!(pngs.len(), 1);
        let stem = pngs[0].with_extension("");
        let svg = fs::read_to_string(stem.with_extension("svg")).unwrap();
        let png = resvg::tiny_skia::Pixmap::decode_png(&fs::read(&pngs[0]).unwrap()).unwrap();
        assert_eq!((png.width(), png.height()), (960 * scale, 560 * scale));
        let tree = resvg::usvg::Tree::from_str(&svg, &Default::default()).unwrap();
        let mut expected = resvg::tiny_skia::Pixmap::new(960 * scale, 560 * scale).unwrap();
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_scale(scale as f32, scale as f32),
            &mut expected.as_mut(),
        );
        assert_eq!(png.data(), expected.data());
        assert!(
            png.data()
                .chunks_exact(4)
                .any(|p| p != [255, 255, 255, 255])
        );
        let jsons = files(root.path(), "json");
        assert_eq!(jsons.len(), 2);
        let a: Value = serde_json::from_slice(&fs::read(&jsons[0]).unwrap()).unwrap();
        let b: Value = serde_json::from_slice(&fs::read(&jsons[1]).unwrap()).unwrap();
        assert_eq!(a, b);
        assert_eq!(a["panels"][0]["points"].as_array().unwrap().len(), 33);
        assert_eq!(files(root.path(), "owner").len(), 2);
        let first = fs::read(&pngs[0]).unwrap();
        let other = setup();
        themes(other.path(), scale, 960, 560);
        assert!(run(other.path(), "epub", &fence, "0.5.4").status.success());
        assert_eq!(fs::read(&files(other.path(), "png")[0]).unwrap(), first);
    }
}

#[test]
fn later_raster_over_budget_and_incomplete_reservation_do_not_install() {
    let root = setup();
    themes(root.path(), 4, 2400, 1200);
    let normal = FENCE.replace("type='scatter'", "theme='test'\ntype='scatter'");
    // Six panels are not needed for the budget check. The single panel at 4x
    // exceeds 64 million pixels only when enough measured panels are present.
    let mut multi =
        String::from("~~~plotters\ncalculation='../calc.toml'\nlayout='vertical'\ntheme='test'\n");
    for _ in 0..2 {
        multi.push_str("[[panel]]\ntitle='Panel'\ntype='line'\n[panel.y]\nvalue='column:rate'\n");
    }
    multi.push_str("~~~\n");
    fs::create_dir_all(root.path().join("src/study/calculations")).unwrap();
    fs::copy(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/explanatory-figures/src/study/calculations/population.toml"
        ),
        root.path().join("src/study/calculations/population.toml"),
    )
    .unwrap();
    fs::copy(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/explanatory-figures/src/study/calculations/population.json"
        ),
        root.path().join("src/study/calculations/population.json"),
    )
    .unwrap();
    multi = multi.replace("../calc.toml", "calculations/population.toml");
    let out = run(root.path(), "epub", &(normal.clone() + &multi), "0.5.4");
    assert!(!out.status.success() && out.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("PNG exceeds"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!root.path().join("src/study/plots").exists());
    themes(root.path(), 1, 960, 560);
    assert!(run(root.path(), "epub", &normal, "0.5.4").status.success());
    let png = files(root.path(), "png").remove(0);
    fs::remove_file(&png).unwrap();
    let out = run(root.path(), "epub", &normal, "0.5.4");
    assert!(!out.status.success() && out.stdout.is_empty() && !png.exists());
    let out = run(root.path(), "epub", &normal, "0.4.52");
    assert!(!out.status.success() && out.stdout.is_empty());
    let out = run(root.path(), "pdf", &normal, "0.5.4");
    assert!(!out.status.success() && out.stdout.is_empty());
}

#[test]
fn static_epub_preserves_math_and_full_precision() {
    let root = setup();
    themes(root.path(), 1, 960, 560);
    let example = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/explanatory-figures/src/study"
    ));
    let dest = root.path().join("src/study");
    fs::create_dir_all(dest.join("calculations")).unwrap();
    fs::create_dir_all(dest.join("data")).unwrap();
    fs::copy(
        example.join("calculations/harmonics.toml"),
        dest.join("calculations/harmonics.toml"),
    )
    .unwrap();
    fs::copy(example.join("data/c2.json"), dest.join("data/c2.json")).unwrap();
    let fence = r#"~~~plotters
calculation="calculations/harmonics.toml"
layout="vertical"
precision=2
[x]
range=[14,24]
[[panel]]
title="Intervals"
type="line"
[panel.y]
value="column:interval"
[panel.equation]
expression="interval"
[[panel]]
title="Keys"
type="line"
[panel.y]
value="field:midi.number"
~~~"#;
    let out = run(root.path(), "epub", fence, "0.5.4");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let book: Value = serde_json::from_slice(&out.stdout).unwrap();
    let text = book["items"][0]["Chapter"]["content"].as_str().unwrap();
    let xml = format!("<root>{text}</root>");
    let doc = roxmltree::Document::parse(&xml).unwrap();
    assert!(text.contains("98.95459223036794"));
    assert!(
        text.contains("1200")
            && text.contains("log subscript (2)")
            && text.contains("f subscript (n + 1)")
            && text.contains("divided by (f subscript (n))")
            && text.contains("I subscript (n)")
    );
    assert!(!text.contains("<details") && !text.contains(".json\"") && !text.contains(".svg\""));
    assert_eq!(
        doc.descendants()
            .filter(|n| n.is_element() && n.tag_name().name() == "table")
            .count(),
        2
    );
    let data: Value =
        serde_json::from_slice(&fs::read(&files(root.path(), "json")[0]).unwrap()).unwrap();
    let math = data["panels"][0]["mathml"].as_str().unwrap();
    assert!(text.contains(math));
    assert_eq!(data["panels"][0]["points"].as_array().unwrap().len(), 11);
    assert_eq!(data["panels"][0]["domain"].as_array().unwrap().len(), 32);
    assert_eq!(data["panels"][1]["domain"].as_array().unwrap().len(), 33);
}

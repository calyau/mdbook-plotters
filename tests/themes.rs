use mdbook_preprocessor::{
    PreprocessorContext,
    book::{Book, Chapter},
    config::Config,
};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const THEME: &str = r##"[themes.base]
series = ["#005A69"]
[themes.other]
series = ["#71389C"]
[themes.unused]
series = ["#112233"]
"##;
fn setup() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    for dir in ["src/a", "src/deep/b", "src/c", "theme"] {
        fs::create_dir_all(root.path().join(dir)).unwrap();
    }
    for dir in ["src/a", "src/deep/b", "src/c"] {
        fs::write(
            root.path().join(dir).join("data.json"),
            r#"{"series":[{"n":1,"v":2},{"n":2,"v":4},{"n":3,"v":3}]}"#,
        )
        .unwrap();
    }
    fs::write(root.path().join("theme/plots.toml"), THEME).unwrap();
    root
}
fn run(root: &Path, settings: Value, extra: &str) -> std::process::Output {
    let mut config = Config::default();
    config.set("preprocessor.plotters", settings).unwrap();
    let ctx = PreprocessorContext::new(root.into(), config, "html".into());
    let mut chapters = Vec::new();
    for (path, theme) in [
        ("a/README.md", ""),
        ("deep/b/README.md", ""),
        ("c/README.md", "theme = \"other\"\n"),
    ] {
        let fence = format!(
            "\x60\x60\x60plotters\n{theme}source = \"data.json\"\nrecords = \"series\"\ntype = \"scatter\"\nx = \"n\"\ny = \"v\"\n{extra}\n\x60\x60\x60\n"
        );
        chapters.push(Chapter::new(path, fence, path, vec![]).into());
    }
    let mut child = Command::new(env!("CARGO_BIN_EXE_mdbook-plotters"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    serde_json::to_writer(
        child.stdin.as_mut().unwrap(),
        &(ctx, Book::new_with_items(chapters)),
    )
    .unwrap();
    drop(child.stdin.take());
    child.wait_with_output().unwrap()
}
fn results(root: &Path, settings: Value) -> Vec<(String, String, Value)> {
    let out = run(root, settings, "");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let book: Value = serde_json::from_slice(&out.stdout).unwrap();
    ["a", "deep/b", "c"]
        .iter()
        .enumerate()
        .map(|(i, dir)| {
            let html = book["items"][i]["Chapter"]["content"].as_str().unwrap();
            let name = html
                .split("href=\"plots/")
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap();
            let file: PathBuf = root.join("src").join(dir).join("plots").join(name);
            let svg = fs::read_to_string(&file).unwrap();
            let data =
                serde_json::from_str(&fs::read_to_string(file.with_extension("json")).unwrap())
                    .unwrap();
            (name.to_owned(), svg, data)
        })
        .collect()
}
fn settings() -> Value {
    json!({"allow-source-writes":true,"assets":"plots","default-theme":"base"})
}
#[test]
fn precedence_edits_and_relocation_are_local_and_numerically_inert() {
    let root = setup();
    let initial = results(root.path(), settings());
    assert_eq!(initial[0].1, initial[1].1);
    assert_ne!(initial[0].0, initial[2].0);
    let file = root.path().join("theme/plots.toml");
    fs::write(&file, THEME.replace("#005A69", "#105A69")).unwrap();
    let selected = results(root.path(), settings());
    for i in 0..2 {
        assert_ne!(initial[i].0, selected[i].0);
        assert_ne!(initial[i].1, selected[i].1);
        assert_eq!(initial[i].2["panels"], selected[i].2["panels"]);
        assert_eq!(initial[i].2["run_identity"], selected[i].2["run_identity"]);
    }
    assert_eq!(initial[2], selected[2]);
    fs::write(
        &file,
        THEME
            .replace("#005A69", "#105A69")
            .replace("#112233", "#445566"),
    )
    .unwrap();
    assert_eq!(selected, results(root.path(), settings()));
    fs::copy(&file, root.path().join("moved.toml")).unwrap();
    let mut moved = settings();
    moved["theme-file"] = json!("moved.toml");
    assert_eq!(selected, results(root.path(), moved.clone()));
    let another = setup();
    fs::copy(&file, another.path().join("theme/plots.toml")).unwrap();
    assert_eq!(selected, results(another.path(), settings()));
    let fallback = results(
        root.path(),
        json!({"allow-source-writes":true,"assets":"plots"}),
    );
    assert_eq!(fallback[2], initial[2]);
    assert_ne!(fallback[0].0, selected[0].0);
}
#[test]
fn invalid_themes_fail_before_any_install() {
    for (catalogue, change) in [
        (THEME.to_owned(), json!({"default-theme":"absent"})),
        (THEME.to_owned(), json!({"theme-file":"absent.toml"})),
        (THEME.to_owned(), json!({"theme-file":"../outside.toml"})),
        (
            THEME.to_owned(),
            json!({"theme-file":"https://example.org/t.toml"}),
        ),
        (
            THEME.replace("series = [\"#005A69\"]", "bogus = 1"),
            json!({}),
        ),
        (THEME.replace("#005A69", "not-a-colour"), json!({})),
        (
            THEME.replace("series = [\"#005A69\"]", "width = 1"),
            json!({}),
        ),
        (
            THEME.replace("series = [\"#005A69\"]", "line-width = 0"),
            json!({}),
        ),
        (
            THEME.replace("series = [\"#005A69\"]", "font = \"Missing Face\""),
            json!({}),
        ),
    ] {
        let root = setup();
        fs::write(root.path().join("theme/plots.toml"), catalogue).unwrap();
        let mut cfg = settings();
        for (k, v) in change.as_object().unwrap() {
            cfg[k] = v.clone();
        }
        let out = run(root.path(), cfg, "");
        assert!(!out.status.success(), "unexpected success");
        for dir in ["src/a", "src/deep/b", "src/c"] {
            assert!(!root.path().join(dir).join("plots").exists());
        }
    }
}
#[cfg(unix)]
#[test]
fn escaping_theme_symlink_is_rejected() {
    let root = setup();
    let outside = tempfile::NamedTempFile::new().unwrap();
    fs::write(outside.path(), THEME).unwrap();
    let link = root.path().join("theme/link.toml");
    std::os::unix::fs::symlink(outside.path(), &link).unwrap();
    let mut cfg = settings();
    cfg["theme-file"] = json!("theme/link.toml");
    assert!(!run(root.path(), cfg, "").status.success());
    assert!(!root.path().join("src/a/plots").exists());
}

#[test]
fn font_bytes_affect_only_selected_style_and_missing_glyphs_fail() {
    let root = setup();
    let font = root.path().join("local.otf");
    fs::copy(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/src/fonts/LatinModernMath-Regular.otf"
        ),
        &font,
    )
    .unwrap();
    let catalogue = THEME.replace(
        "[themes.base]",
        "[themes.base]\nfont = \"Latin Modern Math\"\nfont-file = \"local.otf\"",
    );
    fs::write(root.path().join("theme/plots.toml"), catalogue).unwrap();
    let before = results(root.path(), settings());
    let mut bytes = fs::read(&font).unwrap();
    bytes.extend_from_slice(b"\0\0\0\0");
    fs::write(&font, bytes).unwrap();
    let after = results(root.path(), settings());
    for i in 0..2 {
        assert_ne!(before[i].0, after[i].0);
        assert_eq!(before[i].2["panels"], after[i].2["panels"]);
    }
    assert_eq!(before[2], after[2]);
    let bad = setup();
    let out = run(bad.path(), settings(), "caption = \"x\"\nalt = \"x\"\n");
    assert!(out.status.success());
    let bad = setup();
    let out = run(
        bad.path(),
        settings(),
        "[x]\nfield = \"n\"\nlabel = \"🧬\"\n",
    );
    assert!(!out.status.success());
    assert!(!bad.path().join("src/a/plots").exists());
}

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
    sync::{Arc, Barrier},
};

const FENCE: &str =
    "```plotters\nsource='data.json'\nrecords=''\ntype='scatter'\nx='x'\ny='y'\n```\n";
const DATA: &str = r#"[{"x":1,"y":2},{"x":2,"y":3}]"#;

fn setup() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("src")).unwrap();
    fs::write(root.path().join("src/data.json"), DATA).unwrap();
    root
}

fn context(root: &Path) -> PreprocessorContext {
    let mut config = Config::default();
    config
        .set(
            "preprocessor.plotters",
            json!({"allow-source-writes":true,"assets":"plots"}),
        )
        .unwrap();
    PreprocessorContext::new(root.into(), config, "html".into())
}

fn book(chapters: Vec<Chapter>) -> Book {
    Book::new_with_items(chapters.into_iter().map(Into::into).collect())
}

fn invoke(ctx: &PreprocessorContext, book: &Book) -> Output {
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

fn chapter(content: &str) -> Chapter {
    Chapter::new("First", content.into(), "a.md", vec![])
}

fn outputs(root: &Path, ext: &str) -> Vec<std::path::PathBuf> {
    let dir = root.join("src/plots");
    if !dir.exists() {
        return vec![];
    }
    fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == ext))
        .collect()
}

fn success(root: &Path, content: &str) -> Output {
    let out = invoke(&context(root), &book(vec![chapter(content)]));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

fn failure(out: Output) {
    assert!(!out.status.success());
    assert_ne!(
        out.status.code(),
        Some(101),
        "panic: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stdout.is_empty());
    assert!(!out.stderr.is_empty());
}

#[test]
fn exact_fences_preserve_surrounding_bytes_and_duplicates_share_assets() {
    let root = setup();
    let prefix = "音楽 🎵\r\n\r\ninline `plotters`\r\n\r\n    ```plotters\r\n\r\n<div>\r\n```plotters\r\nx\r\n```\r\n</div>\r\n\r\n````text\r\n```plotters\r\nx\r\n```\r\n````\r\n\r\n```plotters extra\r\nx\r\n```\r\n\r\n";
    let first = FENCE.replace('\n', "\r\n");
    let second = FENCE
        .replace('`', "~")
        .replace("~~~plotters", "~~~  plotters ");
    let content = format!("{prefix}{first}\r\nBetween Ω\r\n\r\n{second}\nEnd\r\n");
    let out = success(root.path(), &content);
    let result: Value = serde_json::from_slice(&out.stdout).unwrap();
    let text = result["items"][0]["Chapter"]["content"].as_str().unwrap();
    assert!(text.starts_with(prefix));
    assert!(text.contains("\r\nBetween Ω\r\n\r\n"));
    assert!(text.ends_with("\nEnd\r\n"));
    assert_eq!(text.matches("<figure>").count(), 2);
    assert_eq!(outputs(root.path(), "svg").len(), 1);
    for bad in [
        "> ```plotters\n> x\n> ```\n",
        "- ```plotters\n  x\n  ```\n",
        "```plotters\nx\n",
    ] {
        let fresh = setup();
        let out = invoke(&context(fresh.path()), &book(vec![chapter(bad)]));
        assert!(String::from_utf8_lossy(&out.stderr).contains("line 1"));
        failure(out);
        assert!(outputs(fresh.path(), "svg").is_empty());
    }
}

#[test]
fn malformed_host_paths_fail_before_writes() {
    let root = setup();
    let mut duplicate = Chapter::new("Second", "short".into(), "a.md", vec![]);
    let out = invoke(
        &context(root.path()),
        &book(vec![chapter(FENCE), duplicate.clone()]),
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("a.md") && err.contains("First") && err.contains("Second"),
        "{err}"
    );
    failure(out);
    duplicate.path = None;
    duplicate.content = FENCE.into();
    failure(invoke(&context(root.path()), &book(vec![duplicate])));
    let mut missing = chapter(FENCE);
    missing.source_path = None;
    failure(invoke(&context(root.path()), &book(vec![missing])));
    let mut ctx = context(root.path());
    ctx.mdbook_version = "0.4.52".into();
    failure(invoke(&ctx, &book(vec![chapter(FENCE)])));
    assert!(outputs(root.path(), "svg").is_empty());
    let draft = Chapter::new_draft("Draft", vec![]);
    assert!(
        invoke(&context(root.path()), &book(vec![draft]))
            .status
            .success()
    );
}

#[test]
fn conflicting_and_partial_files_do_not_get_overwritten() {
    for kind in [
        "unowned",
        "marker",
        "data",
        "partial",
        "sparse-marker",
        "sparse-svg",
    ] {
        let root = setup();
        success(root.path(), FENCE);
        let svg = outputs(root.path(), "svg").pop().unwrap();
        let marker = svg.with_extension("owner");
        let data = svg.with_extension("json");
        let conflict = match kind {
            "unowned" => {
                fs::remove_file(&marker).unwrap();
                svg.clone()
            }
            "marker" => {
                fs::write(&marker, b"bad").unwrap();
                marker.clone()
            }
            "data" => {
                fs::write(&data, b"bad").unwrap();
                data.clone()
            }
            "partial" => {
                fs::remove_file(&data).unwrap();
                marker.clone()
            }
            "sparse-marker" | "sparse-svg" => {
                let p = if kind == "sparse-marker" {
                    marker.clone()
                } else {
                    svg.clone()
                };
                fs::File::create(&p).unwrap().set_len(1 << 30).unwrap();
                p
            }
            _ => unreachable!(),
        };
        let before = fs::metadata(&conflict).unwrap().len();
        let unrelated = root.path().join("src/plots/other.epub.png");
        fs::write(&unrelated, b"keep").unwrap();
        failure(invoke(&context(root.path()), &book(vec![chapter(FENCE)])));
        assert_eq!(fs::metadata(&conflict).unwrap().len(), before);
        assert_eq!(fs::read(unrelated).unwrap(), b"keep");
    }
}

#[test]
fn later_conflict_and_invalid_figure_leave_new_outputs_absent() {
    let root = setup();
    let other = FENCE.replace("y='y'", "y={field='y',label='Other'}");
    success(root.path(), &other);
    let old = outputs(root.path(), "owner").pop().unwrap();
    fs::write(&old, b"conflict").unwrap();
    for content in [
        format!("{FENCE}\n{other}"),
        format!("{FENCE}\n{}", FENCE.replace("'scatter'", "'unknown'")),
    ] {
        failure(invoke(
            &context(root.path()),
            &book(vec![chapter(&content)]),
        ));
        assert_eq!(outputs(root.path(), "svg").len(), 1);
        assert_eq!(fs::read(&old).unwrap(), b"conflict");
    }
}

#[cfg(unix)]
#[test]
fn symlink_marker_file_and_directory_are_rejected() {
    use std::os::unix::fs::symlink;
    for ext in ["owner", "svg", "json", "directory"] {
        let root = setup();
        success(root.path(), FENCE);
        let outside = tempfile::tempdir().unwrap();
        let p = if ext == "directory" {
            root.path().join("src/plots")
        } else {
            outputs(root.path(), ext).pop().unwrap()
        };
        let saved = outside.path().join("saved");
        fs::rename(&p, &saved).unwrap();
        symlink(&saved, &p).unwrap();
        failure(invoke(&context(root.path()), &book(vec![chapter(FENCE)])));
        assert!(fs::symlink_metadata(&p).unwrap().file_type().is_symlink());
    }
}

#[test]
fn concurrent_processes_are_safe_and_retry_reuses_complete_files() {
    let root = setup();
    let barrier = Arc::new(Barrier::new(6));
    let results = std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..6)
            .map(|_| {
                let barrier = Arc::clone(&barrier);
                let path = root.path();
                scope.spawn(move || {
                    let ctx = context(path);
                    let book = book(vec![chapter(FENCE)]);
                    barrier.wait();
                    invoke(&ctx, &book)
                })
            })
            .collect();
        jobs.into_iter()
            .map(|j| j.join().unwrap())
            .collect::<Vec<_>>()
    });
    assert!(results.iter().any(|r| r.status.success()));
    for r in results {
        if !r.status.success() {
            failure(r);
        } else {
            let b: Value = serde_json::from_slice(&r.stdout).unwrap();
            assert!(
                b["items"][0]["Chapter"]["content"]
                    .as_str()
                    .unwrap()
                    .contains("<figure>")
            );
            for ext in ["svg", "json", "owner"] {
                assert_eq!(outputs(root.path(), ext).len(), 1);
            }
        }
    }
    let svg = outputs(root.path(), "svg").pop().unwrap();
    let before = fs::read(&svg).unwrap();
    success(root.path(), FENCE);
    assert_eq!(fs::read(svg).unwrap(), before);
    fs::write(root.path().join("src/plots/old-epub.png"), b"old").unwrap();
    fs::write(root.path().join("src/data.json"), r#"[{"x":1,"y":20}]"#).unwrap();
    success(root.path(), FENCE);
    assert_eq!(outputs(root.path(), "svg").len(), 2);
    assert_eq!(
        fs::read(root.path().join("src/plots/old-epub.png")).unwrap(),
        b"old"
    );
}

#[test]
fn private_inputs_and_relative_paths_obey_boundaries() {
    let root = setup();
    fs::create_dir(root.path().join("src/study")).unwrap();
    fs::create_dir(root.path().join("private")).unwrap();
    fs::write(root.path().join("private/secret.json"), DATA).unwrap();
    let mut ctx = context(root.path());
    ctx.config
        .set(
            "preprocessor.plotters",
            json!({"allow-source-writes":true,"assets":"plots","data-dirs":["private"]}),
        )
        .unwrap();
    let make = |source: &str| {
        let content = FENCE.replace("data.json", source);
        book(vec![Chapter::new(
            "Study",
            content,
            "study/README.md",
            vec![],
        )])
    };
    for source in ["../data.json", "../../private/secret.json"] {
        let out = invoke(&ctx, &make(source));
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    for source in [
        "../../private",
        "../../../escape",
        "/etc/passwd",
        "https://example.com/data",
    ] {
        failure(invoke(&ctx, &make(source)));
    }
    let dir = root.path().join("src/study/plots");
    for p in fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
    {
        let data = fs::read_to_string(p).unwrap();
        assert!(!data.contains(root.path().to_str().unwrap()));
    }
}

use mathscribe::{DataRequest, DataResolver, Document, InputSource};
use mdbook_preprocessor::{
    PreprocessorContext,
    book::{Book, Chapter},
    config::Config,
};
use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
};

const DOC: &str =
    include_str!("../examples/explanatory-figures/src/study/calculations/harmonics.toml");
const DATA: &[u8] = include_bytes!("../examples/explanatory-figures/src/study/data/c2.json");

struct Oracle(InputSource);
impl DataResolver for Oracle {
    type Error = std::io::Error;
    fn resolve(&mut self, _: &DataRequest) -> Result<InputSource, Self::Error> {
        Ok(self.0.clone())
    }
}

fn identity(
    location: &str,
    document: &str,
    input: &str,
    version: &str,
    bytes: &[u8],
    threshold: f64,
) -> String {
    let doc = Document::parse(location, document).unwrap();
    let mut resolver = Oracle(InputSource::new(input, version, "json", bytes).unwrap());
    let run = doc
        .evaluate(&mut resolver, &[("threshold", threshold)])
        .unwrap();
    run.provenance().identity().to_owned()
}

fn invoke(root: &Path, request: &str, dirs: &[&str]) -> std::process::Output {
    let mut config = Config::default();
    config
        .set(
            "preprocessor.plotters",
            json!({
                "allow-source-writes": true, "assets": "plots", "data-dirs": dirs,
                "variants": {"narrow": {"threshold": 90}}
            }),
        )
        .unwrap();
    let ctx = PreprocessorContext::new(root.into(), config, "html".into());
    let chapter = Chapter::new(
        "Study",
        format!("\x60\x60\x60plotters\n{request}\n\x60\x60\x60\n"),
        "study/README.md",
        vec![],
    );
    let mut child = Command::new(env!("CARGO_BIN_EXE_mdbook-plotters"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    serde_json::to_writer(
        child.stdin.as_mut().unwrap(),
        &(ctx, Book::new_with_items(vec![chapter.into()])),
    )
    .unwrap();
    drop(child.stdin.take());
    child.wait_with_output().unwrap()
}

fn projection(root: &Path, request: &str, dirs: &[&str]) -> Value {
    let out = invoke(root, request, dirs);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let book: Value = serde_json::from_slice(&out.stdout).unwrap();
    let html = book["items"][0]["Chapter"]["content"].as_str().unwrap();
    let name = html
        .split("href=\"plots/")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    serde_json::from_slice(
        &fs::read(
            root.join("src/study/plots")
                .join(name.replace(".svg", ".json")),
        )
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn public_c2_matches_the_published_identity_contract() {
    assert_eq!(
        format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(DATA)),
        "b259211e8547f9c5cd3678e5cca6e6947ee66745dc82aad1cea5b5ca4d3596a5"
    );
    let root = tempfile::tempdir().unwrap();
    for dir in ["src/study", "src/study/calculations", "src/study/data"] {
        fs::create_dir_all(root.path().join(dir)).unwrap();
    }
    fs::write(
        root.path().join("src/study/calculations/harmonics.toml"),
        DOC,
    )
    .unwrap();
    fs::write(root.path().join("src/study/data/c2.json"), DATA).unwrap();
    let request =
        "calculation='calculations/harmonics.toml'\ntype='line'\ny='column:interval'\nprecision=2";
    for (suffix, threshold) in [("", 100.), ("\nvariant='narrow'", 90.)] {
        let data = projection(root.path(), &format!("{request}{suffix}"), &[]);
        let expected = identity(
            "study/calculations/harmonics.toml",
            DOC,
            "study/data/c2.json",
            "unversioned",
            DATA,
            threshold,
        );
        assert_eq!(data["run_identity"], expected);
        assert_eq!(data["source"], "src/study/calculations/harmonics.toml");
        if threshold == 100. {
            assert_eq!(
                expected,
                "ee046367506138de92bc81b4bbdb633490ec3f0ddb11ffe4ba025f865d42bab4"
            );
        }
    }
}

#[test]
fn private_input_preserves_full_length_and_separate_namespace() {
    let root = tempfile::tempdir().unwrap();
    for dir in ["src/study", "src/private", "private"] {
        fs::create_dir_all(root.path().join(dir)).unwrap();
    }
    let long = "x".repeat(248);
    let private_id = format!("private/{long}");
    assert_eq!(private_id.len(), 256);
    fs::write(root.path().join(&private_id), DATA).unwrap();
    let document = DOC.replace("../data/c2.json", &format!("../{private_id}"));
    fs::write(root.path().join("src/calc.toml"), &document).unwrap();
    let request = "calculation='../calc.toml'\ntype='line'\ny='column:interval'";
    assert!(!invoke(root.path(), request, &[]).status.success());
    let data = projection(root.path(), request, &["private"]);
    assert_eq!(
        data["run_identity"],
        identity(
            "calc.toml",
            &document,
            &private_id,
            "document-data-v1",
            DATA,
            100.
        )
    );
    assert!(
        InputSource::new(
            &format!("book-root://{private_id}"),
            "unversioned",
            "json",
            DATA
        )
        .is_err()
    );

    // Same ID and bytes in different namespaces still have distinct versions.
    let short = "private/c2.json";
    fs::write(root.path().join(short), DATA).unwrap();
    fs::write(root.path().join("src").join(short), DATA).unwrap();
    let document = DOC.replace("../data/c2.json", short);
    fs::write(root.path().join("src/calc.toml"), &document).unwrap();
    let public = projection(root.path(), request, &["private"]);
    let public_expected = identity("calc.toml", &document, short, "unversioned", DATA, 100.);
    assert_eq!(public["run_identity"], public_expected);
    let private_doc = DOC.replace("../data/c2.json", &format!("../{short}"));
    fs::write(root.path().join("src/calc.toml"), &private_doc).unwrap();
    let private = projection(root.path(), request, &["private"]);
    let private_expected = identity(
        "calc.toml",
        &private_doc,
        short,
        "document-data-v1",
        DATA,
        100.,
    );
    assert_eq!(private["run_identity"], private_expected);
    assert_ne!(public_expected, private_expected);

    // A generated document outside src retains its book-root publication location.
    let generated =
        include_str!("../examples/explanatory-figures/src/study/calculations/ideal.toml");
    fs::write(root.path().join("private/ideal.toml"), generated).unwrap();
    let generated_data = projection(
        root.path(),
        "calculation='../../private/ideal.toml'\ntype='line'\ny='column:interval'",
        &["private"],
    );
    let doc = Document::parse("book-root://private/ideal.toml", generated).unwrap();
    let run = doc.evaluate_generated(&[]).unwrap();
    assert_eq!(generated_data["run_identity"], run.provenance().identity());
    assert_eq!(generated_data["source"], "private/ideal.toml");
    assert!(
        !generated_data
            .to_string()
            .contains(root.path().to_str().unwrap())
    );
}

#[test]
fn public_identity_tracks_bytes_and_is_independent_of_book_root() {
    let request = "calculation='../calc.toml'\ntype='line'\ny='column:interval'";
    let a = tempfile::tempdir().unwrap();
    let b = tempfile::tempdir().unwrap();
    for root in [a.path(), b.path()] {
        fs::create_dir_all(root.join("src/study")).unwrap();
        fs::create_dir_all(root.join("src/data")).unwrap();
        fs::write(
            root.join("src/calc.toml"),
            DOC.replace("../data/c2.json", "data/c2.json"),
        )
        .unwrap();
        fs::write(root.join("src/data/c2.json"), DATA).unwrap();
    }
    let base = projection(a.path(), request, &[]);
    assert_eq!(
        base["run_identity"],
        projection(b.path(), request, &[])["run_identity"]
    );
    fs::write(
        b.path().join("src/calc.toml"),
        format!(
            "{}\n# changed bytes\n",
            DOC.replace("../data/c2.json", "data/c2.json")
        ),
    )
    .unwrap();
    let doc_change = projection(b.path(), request, &[]);
    assert_ne!(base["run_identity"], doc_change["run_identity"]);
    fs::write(
        b.path().join("src/calc.toml"),
        DOC.replace("../data/c2.json", "data/c2.json"),
    )
    .unwrap();
    let mut changed = DATA.to_vec();
    changed.push(b' ');
    fs::write(b.path().join("src/data/c2.json"), changed).unwrap();
    let data_change = projection(b.path(), request, &[]);
    assert_ne!(base["run_identity"], data_change["run_identity"]);
    assert_eq!(base["panels"], data_change["panels"]);
}

#[cfg(unix)]
#[test]
fn native_input_cannot_escape_through_a_symlink() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("src/study")).unwrap();
    fs::create_dir_all(root.path().join("src/data")).unwrap();
    fs::write(
        root.path().join("src/calc.toml"),
        DOC.replace("../data/c2.json", "data/c2.json"),
    )
    .unwrap();
    fs::write(outside.path().join("c2.json"), DATA).unwrap();
    std::os::unix::fs::symlink(
        outside.path().join("c2.json"),
        root.path().join("src/data/c2.json"),
    )
    .unwrap();
    assert!(
        !invoke(
            root.path(),
            "calculation='../calc.toml'\ntype='line'\ny='column:interval'",
            &[]
        )
        .status
        .success()
    );
}

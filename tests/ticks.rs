use mdbook_plotters::run;
use mdbook_preprocessor::{
    PreprocessorContext,
    book::{Book, Chapter},
    config::Config,
};
use serde_json::json;
use std::{collections::HashSet, fs};

#[test]
fn singleton_irregular_and_large_neighbours_have_distinct_tick_labels() {
    for xs in [
        vec![1_i64],
        vec![-17, 2, 93],
        vec![9_007_199_254_740_990, 9_007_199_254_740_991],
    ] {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("src")).unwrap();
        let rows: Vec<_> = xs.iter().map(|x| json!({"x": x, "y": -3.0})).collect();
        fs::write(
            root.path().join("src/data.json"),
            serde_json::to_vec(&rows).unwrap(),
        )
        .unwrap();
        let mut config = Config::default();
        config
            .set("preprocessor.plotters", json!({"allow-source-writes":true}))
            .unwrap();
        let ctx = PreprocessorContext::new(root.path().into(), config, "html".into());
        let content =
            "```plotters\nsource='data.json'\nrecords=''\ntype='scatter'\nx='x'\ny='y'\n```\n";
        let book = Book::new_with_items(vec![
            Chapter::new("C", content.into(), "c.md", vec![]).into(),
        ]);
        run(serde_json::to_vec(&(ctx, book)).unwrap().as_slice()).unwrap();
        let svg = fs::read_dir(root.path().join("src/plotters-assets"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| p.extension().is_some_and(|s| s == "svg"))
            .unwrap();
        let svg = fs::read_to_string(svg).unwrap();
        let lines: Vec<_> = svg.lines().collect();
        let ticks: Vec<_> = lines
            .windows(2)
            .filter(|l| l[0].contains("y=\"482\"") && l[0].starts_with("<text "))
            .map(|l| l[1])
            .collect();
        assert!(ticks.len() >= 2, "{xs:?}: {ticks:?}");
        assert_eq!(
            ticks.len(),
            ticks.iter().collect::<HashSet<_>>().len(),
            "{xs:?}: {ticks:?}"
        );
    }
}

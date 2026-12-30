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

#[test]
fn y_ticks_preserve_nearby_values_and_remain_readable() {
    for ys in [
        vec![1.00000001, 1.00000002],
        vec![-1.00000001, -1.00000002],
        vec![1.00000001e-100, 1.00000002e-100],
        vec![-48.68205763524344, 45.03557246425059],
        vec![7.0, 7.0],
        vec![0.0],
        vec![1000.0, 9000.0],
        vec![1.001, 1.002],
    ] {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("src")).unwrap();
        let rows: Vec<_> = ys
            .iter()
            .enumerate()
            .map(|(i, y)| json!({"x":i+1,"y":y}))
            .collect();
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
            "~~~plotters\nsource='data.json'\nrecords=''\ntype='scatter'\nx='x'\ny='y'\n~~~\n";
        let book = Book::new_with_items(vec![
            Chapter::new("C", content.into(), "c.md", vec![]).into(),
        ]);
        run(serde_json::to_vec(&(ctx, book)).unwrap().as_slice()).unwrap();
        let dir = root.path().join("src/plotters-assets");
        let file = |ext: &str| {
            fs::read_dir(&dir)
                .unwrap()
                .map(|e| e.unwrap().path())
                .find(|p| p.extension().is_some_and(|s| s == ext))
                .unwrap()
        };
        let svg = fs::read_to_string(file("svg")).unwrap();
        let projection: serde_json::Value =
            serde_json::from_slice(&fs::read(file("json")).unwrap()).unwrap();
        for (i, y) in ys.iter().enumerate() {
            assert_eq!(projection["points"][i][1].as_f64().unwrap(), *y);
        }
        let lines: Vec<_> = svg.lines().collect();
        let ticks: Vec<_> = lines
            .windows(2)
            .filter(|l| l[0].starts_with("<text x=\"113\"") && l[0].contains("text-anchor=\"end\""))
            .map(|l| {
                (
                    l[0].split(" y=\"")
                        .nth(1)
                        .unwrap()
                        .split('"')
                        .next()
                        .unwrap(),
                    l[1],
                )
            })
            .collect();
        assert!(ticks.len() >= 2, "{ys:?}: {ticks:?}");
        let positions: HashSet<_> = ticks.iter().map(|t| t.0).collect();
        let labels: HashSet<_> = ticks.iter().map(|t| t.1).collect();
        assert_eq!(positions.len(), ticks.len(), "{ys:?}: {ticks:?}");
        assert_eq!(labels.len(), ticks.len(), "{ys:?}: {ticks:?}");
        let bounds = projection["bounds"].as_array().unwrap();
        let lo = bounds[2].as_f64().unwrap();
        let hi = bounds[3].as_f64().unwrap();
        let magnitude = lo.abs().max(hi.abs());
        let offset = if magnitude > 0.0 && hi - lo < magnitude * 0.0001 {
            ys[0]
        } else {
            0.0
        };
        for (position, label) in &ticks {
            let pixel: f64 = position.parse().unwrap();
            let expected = (lo - offset) + (471.0 - pixel) / 443.0 * (hi - lo);
            let actual: f64 = label.parse().unwrap();
            assert!(
                (actual - expected).abs() < (hi - lo) * 0.01,
                "{ys:?}: pixel {pixel}, label {label}, expected {expected:e}"
            );
        }
        assert!(
            ticks
                .iter()
                .all(|(_, s)| s.len() <= 15 && s.parse::<f64>().is_ok_and(f64::is_finite)),
            "{ys:?}: {ticks:?}"
        );
    }
}

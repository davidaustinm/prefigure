//! `<read>` and `<image>` take their files from the `FileReader` a build is given,
//! under the path Python would open. Reading from disk, the default, is covered by
//! the snapshots in `expected_svgs.rs`.

mod common;

use common::stub_labels;
use prefig_core::core::files::FileReader;
use prefig_core::engine::build_source_with_files;
use prefig_core::xml;
use std::cell::RefCell;
use std::rc::Rc;

/// Has one file, whatever its path, and remembers the paths it was asked for.
struct OneFile {
    contents: Option<&'static [u8]>,
    asked: Rc<RefCell<Vec<String>>>,
}

impl FileReader for OneFile {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.asked.borrow_mut().push(path.to_string());
        self.contents.map(|c| c.to_vec())
    }
}

/// Build `body` in a diagram; return the SVG and the paths that were read.
fn build(
    body: &str,
    environment: &str,
    publication: Option<&str>,
    contents: Option<&'static [u8]>,
) -> (String, Vec<String>) {
    let source = format!(
        r#"<diagram dimensions="(100,100)" margins="5"><coordinates bbox="(0,0,10,10)">{body}</coordinates></diagram>"#
    );
    let asked = Rc::new(RefCell::new(Vec::new()));
    let files = OneFile {
        contents,
        asked: asked.clone(),
    };
    let (svg, _) = build_source_with_files(
        "svg",
        &source,
        "files-test",
        environment,
        stub_labels(),
        publication.map(|p| xml::parse_str(p).unwrap()),
        false,
        Box::new(files),
    )
    .unwrap();
    let asked = asked.borrow().clone();
    (svg, asked)
}

const READ: &str = r#"<read filename="t.csv" name="t"/><scatter data="t" x="a" y="b"/>"#;
const IMAGE: &str = r#"<image source="p.png"><circle center="(0,0)" radius="1"/></image>"#;
const SVG_IMAGE: &str = r#"<image source="p.svg"><circle center="(0,0)" radius="1"/></image>"#;
/// Drawn after the element being tested; it should always be there.
const AFTER: &str = r#"<rectangle at="after" lower-left="(1,1)" dimensions="(1,1)"/>"#;

#[test]
fn a_table_comes_from_the_reader() {
    let (svg, asked) = build(READ, "pyodide", None, Some(b"a,b\n1,2\n3,4\n"));
    assert_eq!(svg.matches("<circle").count(), 2);
    assert_eq!(asked, ["t.csv"]);
}

/// How Python's `csv` and `float` read a table: the same files and points as
/// `test_a_table_is_read_as_csv_and_float_do` in `packages/tests/test_missing_files.py`.
#[test]
fn a_table_is_read_as_python_reads_it() {
    let cases: [(&'static str, &[&str]); 12] = [
        ("a,b\n1, 2\n 3 ,4\n", &["15.0,85.0", "35.0,65.0"]),
        ("a,b\n1_0,2\n", &["105.0,85.0"]),
        ("a,b,s\n1,2,it's\n3,4,x\n", &["15.0,85.0", "35.0,65.0"]),
        ("a,b,s\n1,2,x'\n3,4,x\n", &["15.0,85.0", "35.0,65.0"]),
        ("a,b,s\n1,2,'x, y'\n3,4,x\n", &["15.0,85.0", "35.0,65.0"]),
        (
            "a,s,b\n1,'it''s,\n',2\n3,x,4\n",
            &["15.0,85.0", "35.0,65.0"],
        ),
        (
            "a,s,b\n1,'x'y,2\n3,'x'y'z',4\n",
            &["15.0,85.0", "35.0,65.0"],
        ),
        ("a,b\r\n1,2\r\n3,4\r\n", &["15.0,85.0", "35.0,65.0"]),
        ("a,b\r1,2\r3,4", &["15.0,85.0", "35.0,65.0"]),
        // blank lines are skipped, wherever they are
        ("a,b\n1,2\n\n3,4\n", &["15.0,85.0", "35.0,65.0"]),
        ("\na,b\n\n1,2\n3,4\n\n\n", &["15.0,85.0", "35.0,65.0"]),
        ("a,b\r\n1,2\r\n\r\n3,4\r\n", &["15.0,85.0", "35.0,65.0"]),
    ];
    for (csv, points) in cases {
        let (svg, _) = build(READ, "pyodide", None, Some(csv.as_bytes()));
        let drawn: Vec<String> = svg
            .split("<circle")
            .skip(1)
            .map(|circle| {
                let value = |name: &str| {
                    let from = circle.find(name).unwrap() + name.len();
                    circle[from..].split('"').next().unwrap().to_string()
                };
                format!("{},{}", value(" cx=\""), value(" cy=\""))
            })
            .collect();
        assert_eq!(drawn, points, "{csv:?}");
    }
}

/// A row with too few values, or a value that isn't a number, loses only its
/// own point, as `test_a_row_without_a_number_loses_only_its_point` checks in
/// Python.
#[test]
fn a_row_without_a_number_loses_only_its_point() {
    for csv in ["a,b\n1,2\n2\n3,4\n", "a,b\n1,2\n2,NA\n3,4\n"] {
        let body = format!("{READ}{AFTER}");
        let (svg, _) = build(&body, "pyodide", None, Some(csv.as_bytes()));
        assert_eq!(svg.matches("<circle").count(), 2, "{csv:?}");
        assert!(svg.contains("after"), "{csv:?}");
    }
}

#[test]
fn a_missing_table_leaves_the_rest_of_the_diagram() {
    let body = format!("{READ}{AFTER}");
    let (svg, _) = build(&body, "pyodide", None, None);
    assert_eq!(svg.matches("<circle").count(), 0);
    assert!(svg.contains("after"));
}

#[test]
fn a_table_that_is_not_utf8_leaves_the_rest_of_the_diagram() {
    let body = format!("{READ}{AFTER}");
    let (svg, _) = build(&body, "pyodide", None, Some(b"a,b\n\xff,2\n"));
    assert_eq!(svg.matches("<circle").count(), 0);
    assert!(svg.contains("after"));
}

#[test]
fn a_histogram_of_a_missing_table_leaves_the_rest_of_the_diagram() {
    let body = format!(r#"<read filename="t.csv" name="t"/><histogram data="t['a']"/>{AFTER}"#);
    let (svg, _) = build(&body, "pyodide", None, None);
    assert!(svg.contains("after"));
}

#[test]
fn a_picture_comes_from_the_reader() {
    let (svg, asked) = build(IMAGE, "pyodide", None, Some(&[1, 2, 3]));
    assert!(svg.contains("data:image/png;base64,AQID"));
    assert_eq!(asked, ["p.png"]);
}

#[test]
fn a_missing_picture_leaves_the_rest_of_the_diagram() {
    let body = format!("{IMAGE}{AFTER}");
    let (svg, _) = build(&body, "pyodide", None, None);
    assert!(!svg.contains("<image"));
    assert!(svg.contains("after"));
}

#[test]
fn a_bad_svg_picture_leaves_the_rest_of_the_diagram() {
    let body = format!("{SVG_IMAGE}{AFTER}");
    let contents: [Option<&'static [u8]>; 3] = [None, Some(b"<svg>\xff</svg>"), Some(b"<svg>")];
    for contents in contents {
        let (svg, _) = build(&body, "pyodide", None, contents);
        assert!(!svg.contains("<foreignObject"));
        assert!(svg.contains("after"));
    }
}

#[test]
fn the_reader_is_asked_for_the_path_python_would_open() {
    let publication = r#"<prefigure><directories data="assets"/></prefigure>"#;
    for (body, name) in [(READ, "t.csv"), (IMAGE, "p.png")] {
        let (_, asked) = build(body, "pretext", None, None);
        assert_eq!(asked, [format!("data/{name}")]);
        let (_, asked) = build(body, "pf_cli", Some(publication), None);
        assert_eq!(asked, [format!("assets/{name}")]);
        // a page has files but no directories to put them in
        let (_, asked) = build(body, "pyodide", Some(publication), None);
        assert_eq!(asked, [name]);
    }
}

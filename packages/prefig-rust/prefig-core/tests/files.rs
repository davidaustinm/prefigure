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

#[test]
fn a_table_comes_from_the_reader() {
    let (svg, asked) = build(READ, "pyodide", None, Some(b"a,b\n1,2\n3,4\n"));
    assert_eq!(svg.matches("<circle").count(), 2);
    assert_eq!(asked, ["t.csv"]);
}

#[test]
fn a_missing_table_leaves_the_rest_of_the_diagram() {
    let body = format!(r#"{READ}<rectangle at="after" lower-left="(1,1)" dimensions="(1,1)"/>"#);
    let (svg, _) = build(&body, "pyodide", None, None);
    assert_eq!(svg.matches("<circle").count(), 0);
    assert!(svg.contains("after"));
}

#[test]
fn a_picture_comes_from_the_reader() {
    let (svg, asked) = build(IMAGE, "pyodide", None, Some(&[1, 2, 3]));
    assert!(svg.contains("data:image/png;base64,AQID"));
    assert_eq!(asked, ["p.png"]);
}

#[test]
fn the_reader_is_asked_for_the_path_python_would_open() {
    let publication = r#"<prefigure><directories data="assets"/></prefigure>"#;
    for (body, name) in [(READ, "t.csv"), (IMAGE, "p.png")] {
        let (_, asked) = build(body, "pretext", None, None);
        assert_eq!(asked, [format!("data/{name}")]);
        let (_, asked) = build(body, "pf_cli", Some(publication), None);
        assert_eq!(asked, [format!("assets/{name}")]);
    }
}

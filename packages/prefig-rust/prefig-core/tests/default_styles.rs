//! Defaults in a publication file that apply styles, mirroring
//! tests/test_default_styles.py. A default such as
//! `<graph apply-styles="dashed"/>` has its styles replaced by the attributes
//! they supply once every style is defined, so it works like a default that
//! gives those attributes itself. An element's own attributes and styles come
//! first, then the default's own attributes, then the attributes of the
//! default's styles. The label tests check attributes, not where text goes.

mod common;

use common::stub_labels;
use prefig_core::engine::build_source_with;
use prefig_core::xml::{self, El};

const PUBLICATION: &str = r#"
<prefigure>
  <define-style name="dashed" dash="5 5" stroke="red"/>
  <define-style name="thick" thickness="6" stroke="purple"/>
  <graph apply-styles="dashed"/>
  <circle stroke="green" apply-styles="dashed"/>
  <line apply-styles="late"/>
  <define-style name="late" stroke="orange"/>
  <label apply-styles="loud"/>
  <define-style name="loud" color="red" font-size="20"/>
</prefigure>"#;

/// Build `body` with PUBLICATION; return the SVG root.
fn build(body: &str, source_styles: &str) -> El {
    let source = format!(
        r#"<diagram dimensions="(100,100)" margins="5">
  {source_styles}
  <definition>f(x)=x</definition>
  <coordinates bbox="(0,0,4,4)">{body}</coordinates>
</diagram>"#
    );
    let (svg, _) = build_source_with(
        "svg",
        &source,
        "styles-test",
        "pf_cli",
        stub_labels(),
        Some(xml::parse_str(PUBLICATION).unwrap()),
        false,
    )
    .unwrap();
    xml::parse_str(&svg).unwrap()
}

fn elements(root: &El, tags: &[&str]) -> Vec<El> {
    xml::iter_subtree(root)
        .into_iter()
        .filter(|el| tags.contains(&el.borrow().tag.as_str()))
        .collect()
}

/// The stroke, dash pattern and width of the one stroked path or line.
fn stroked_path(root: &El) -> (Option<String>, Option<String>, Option<String>) {
    let paths: Vec<El> = elements(root, &["path", "line"])
        .into_iter()
        .filter(|el| !matches!(el.borrow().get("stroke").as_deref(), None | Some("none")))
        .collect();
    assert_eq!(paths.len(), 1);
    let path = paths[0].borrow();
    (
        path.get("stroke"),
        path.get("stroke-dasharray"),
        path.get("stroke-width"),
    )
}

fn some(s: &str) -> Option<String> {
    Some(s.to_string())
}

#[test]
fn a_default_applies_its_style() {
    let (stroke, dash, _) = stroked_path(&build(r#"<graph function="f"/>"#, ""));
    assert_eq!((stroke, dash), (some("red"), some("5 5")));
}

#[test]
fn an_explicit_attribute_beats_the_default_style() {
    let (stroke, dash, _) = stroked_path(&build(r#"<graph function="f" stroke="blue"/>"#, ""));
    assert_eq!((stroke, dash), (some("blue"), some("5 5")));
}

#[test]
fn an_element_style_beats_the_default_style() {
    let path = stroked_path(&build(r#"<graph function="f" apply-styles="thick"/>"#, ""));
    assert_eq!(path, (some("purple"), some("5 5"), some("6")));
}

#[test]
fn the_default_attributes_beat_its_style() {
    let (stroke, dash, _) = stroked_path(&build(r#"<circle center="(2,2)" radius="1"/>"#, ""));
    assert_eq!((stroke, dash), (some("green"), some("5 5")));
}

#[test]
fn a_style_defined_after_the_default() {
    let (stroke, _, _) = stroked_path(&build(r#"<line p1="(0,0)" p2="(4,4)"/>"#, ""));
    assert_eq!(stroke, some("orange"));
}

#[test]
fn a_source_style_beats_the_publication_style() {
    let (stroke, dash, _) = stroked_path(&build(
        r#"<graph function="f"/>"#,
        r#"<define-style name="dashed" dash="2 2" stroke="teal"/>"#,
    ));
    assert_eq!((stroke, dash), (some("teal"), some("2 2")));
}

#[test]
fn a_label_default_applies_its_style() {
    let root = build(r#"<label anchor="(2,2)">A</label>"#, "");
    let texts: Vec<(Option<String>, Option<String>)> = elements(&root, &["text"])
        .iter()
        .map(|el| (el.borrow().get("fill"), el.borrow().get("font-size")))
        .collect();
    assert_eq!(texts, [(some("red"), some("20"))]);
}

#[test]
fn a_label_inside_another_element_gets_the_default_style() {
    // such a label gets its defaults after its own styles are applied
    let root = build(r#"<point p="(1,1)">B</point>"#, "");
    let texts: Vec<(Option<String>, Option<String>)> = elements(&root, &["text"])
        .iter()
        .map(|el| (el.borrow().get("fill"), el.borrow().get("font-size")))
        .collect();
    assert_eq!(texts, [(some("red"), some("20"))]);
}

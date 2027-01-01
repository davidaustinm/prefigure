//! A legend's key for a curve is an SVG line, so it takes the SVG versions of
//! the curve's attributes, as `get_1d_attr` gives them, mirroring
//! tests/test_legend.py: `thickness` becomes `stroke-width`, `dash` becomes
//! `stroke-dasharray`, and a color name such as `gray` is converted. Every key
//! is drawn with the same width.

mod common;

use common::stub_labels;
use prefig_core::engine::build_source;
use prefig_core::xml;

const SOURCE: &str = r#"
<diagram dimensions="(200,200)" margins="5">
  <definition>f(x)=x</definition>
  <define-style name="dashed" dash="8 4"/>
  <coordinates bbox="(0,0,4,4)">
    <graph at="solid" function="f" stroke="blue" thickness="3"/>
    <graph at="dashed" function="f" stroke="gray" apply-styles="dashed"/>
    <legend anchor="(0,4)" alignment="se">
      <item ref="solid">A</item>
      <item ref="dashed">B</item>
    </legend>
  </coordinates>
</diagram>"#;

/// The legend's key lines, in order.
fn keys() -> Vec<xml::El> {
    let (svg, _) = build_source("svg", SOURCE, "legend-test", "pf_cli", stub_labels()).unwrap();
    let root = xml::parse_str(&svg).unwrap();
    xml::iter_subtree(&root)
        .into_iter()
        .filter(|el| {
            let el = el.borrow();
            el.tag == "line" && el.get("stroke").is_some() && el.get("id").is_none()
        })
        .collect()
}

#[test]
fn a_key_takes_the_svg_attributes_of_its_curve() {
    let keys = keys();
    assert_eq!(keys.len(), 2);
    let (solid, dashed) = (keys[0].borrow(), keys[1].borrow());
    assert_eq!(solid.get("stroke").as_deref(), Some("blue"));
    assert_eq!(solid.get("stroke-dasharray"), None);
    assert_eq!(dashed.get("stroke").as_deref(), Some("#777"));
    assert_eq!(dashed.get("stroke-dasharray").as_deref(), Some("8 4"));
    for key in [&solid, &dashed] {
        assert_eq!(key.get("stroke-width").as_deref(), Some("2"));
        assert_eq!(key.get("thickness"), None);
        assert_eq!(key.get("dash"), None);
    }
}

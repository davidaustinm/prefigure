//! Color palettes chosen and defined in a publication file, mirroring
//! tests/test_palettes.py: `<define-palette>` adds palettes and `<palette>`
//! chooses one when `<diagram>` has no `palette` attribute. The diagrams have
//! no labels, so they don't depend on fonts or MathJax.

use prefig_core::core::label::LabelState;
use prefig_core::engine::build_source_with;
use prefig_core::xml;

/// Build a diagram with an optional publication file; return every stroke in
/// the SVG, in document order.
fn strokes(diagram: &str, publication: Option<&str>, format: &str) -> Vec<String> {
    let publication = publication.map(|p| xml::parse_str(p).unwrap());
    let (svg, _) = build_source_with(
        format,
        diagram,
        "palette-test",
        "pf_cli",
        LabelState::local(format),
        publication,
        false,
    )
    .unwrap();
    let root = xml::parse_str(&svg).unwrap();
    xml::iter_subtree(&root)
        .iter()
        .filter_map(|el| el.borrow().get("stroke"))
        .collect()
}

fn diagram(palette: Option<&str>) -> String {
    let attr = palette
        .map(|p| format!(r#" palette="{p}""#))
        .unwrap_or_default();
    format!(
        r#"<diagram dimensions="(100,100)" margins="5"{attr}>
  <coordinates bbox="(0,0,4,4)">
    <line p1="(0,0)" p2="(4,4)" stroke="blue"/>
    <line p1="(0,1)" p2="(4,1)" stroke="gray"/>
    <line p1="(0,2)" p2="(4,2)" stroke="highlight"/>
  </coordinates>
</diagram>"#
    )
}

// <line> already turns gray into #777 (utilities::get_color), whatever the
// palette.

#[test]
fn publication_palette_is_the_default() {
    let publication = r#"<prefigure><palette name="okabe-ito"/></prefigure>"#;
    assert_eq!(
        strokes(&diagram(None), Some(publication), "svg"),
        ["#0072B2", "#777", "highlight"]
    );
}

#[test]
fn author_palette_overrides_publication() {
    let publication = r#"<prefigure><palette name="okabe-ito"/></prefigure>"#;
    assert_eq!(
        strokes(&diagram(Some("svg")), Some(publication), "svg"),
        ["blue", "#777", "highlight"]
    );
}

#[test]
fn define_palette_extends_a_builtin() {
    let publication = r##"<pf:prefigure xmlns:pf="https://prefigure.org">
  <pf:define-palette name="Mine" extends="okabe-ito">
    <pf:color name="blue" value="#112233"/>
    <pf:color name="Highlight" value="#CC79A7"/>
  </pf:define-palette>
  <pf:palette name="mine"/>
</pf:prefigure>"##;
    assert_eq!(
        strokes(&diagram(None), Some(publication), "svg"),
        ["#112233", "#777", "#CC79A7"]
    );
}

#[test]
fn define_palette_without_extends_has_only_its_colors() {
    let publication = r##"<prefigure>
  <define-palette name="mine">
    <color name="highlight" value="#CC79A7"/>
  </define-palette>
</prefigure>"##;
    assert_eq!(
        strokes(&diagram(Some("mine")), Some(publication), "svg"),
        ["blue", "#777", "#CC79A7"]
    );
}

#[test]
fn tactile_ignores_the_palette() {
    let publication = r#"<prefigure><palette name="okabe-ito"/></prefigure>"#;
    let result = strokes(&diagram(None), Some(publication), "tactile");
    assert!(!result.iter().any(|s| s == "#0072B2"), "{result:?}");
}

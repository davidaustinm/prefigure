//! No id is repeated in a diagram, mirroring tests/test_unique_ids.py: a label
//! doesn't copy its object's id, a triangle's polygon doesn't copy the
//! triangle's, and the first axes, grid and grid-axes keep their names while
//! later ones are numbered from 2. The corpus is checked by the snapshot
//! comparison, whose snapshots the Python test checks for repeated ids.

mod common;

use common::stub_labels;
use prefig_core::engine::build_source;
use prefig_core::xml;
use std::collections::{HashMap, HashSet};

/// Build `body` in a diagram with annotations of its own, since default
/// annotations, such as those of <grid-axes>, are added only then. Returns
/// the SVG and the annotations.
fn build(body: &str) -> (xml::El, xml::El) {
    let source = format!(
        r#"<diagram dimensions="(200,200)" margins="5">
  <coordinates bbox="(-4,-4,4,4)">{body}</coordinates>
  <annotations>
    <annotation ref="figure" text="A test diagram"/>
  </annotations>
</diagram>"#
    );
    let (svg, annotations) = build_source("svg", &source, "ids", "pf_cli", stub_labels()).unwrap();
    (
        xml::parse_str(&svg).unwrap(),
        xml::parse_str(&annotations.expect("annotations")).unwrap(),
    )
}

fn ids(root: &xml::El) -> Vec<String> {
    xml::iter_subtree(root)
        .iter()
        .filter_map(|el| el.borrow().get("id"))
        .collect()
}

fn repeated(root: &xml::El) -> Vec<String> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for id in ids(root) {
        *counts.entry(id).or_insert(0) += 1;
    }
    let mut repeated: Vec<String> = counts
        .into_iter()
        .filter(|(_, n)| *n > 1)
        .map(|(id, _)| id)
        .collect();
    repeated.sort();
    repeated
}

/// Every SVG id the written annotations name.
fn referenced(annotations: &xml::El) -> HashSet<String> {
    let mut names = HashSet::new();
    for el in xml::iter_subtree(annotations) {
        let el = el.borrow();
        match el.tag.as_str() {
            "annotation" => names.extend(el.get("id")),
            "active" | "passive" | "grouped" => names.extend(el.text.clone()),
            _ => {}
        }
    }
    names
}

fn contains_all(have: &[String], want: &[&str]) -> bool {
    want.iter().all(|w| have.iter().any(|h| h == w))
}

#[test]
fn a_label_does_not_repeat_its_objects_id() {
    let (root, _) = build(
        r#"<point at="P" p="(1,1)">P</point><vector at="v" v="(2,1)">v</vector>
           <triangle at="T" vertices="((0,0),(2,0),(0,2))"/>"#,
    );
    assert_eq!(repeated(&root), Vec::<String>::new());
    assert!(contains_all(&ids(&root), &["ids-P", "ids-v", "ids-T"]));
}

#[test]
fn the_first_axes_and_grid_keep_their_names() {
    let (root, annotations) = build("<grid-axes/>");
    let names = ["ids-grid-axes", "ids-grid", "ids-axes"];
    assert!(contains_all(&ids(&root), &names));
    let refs = referenced(&annotations);
    assert!(names.iter().all(|n| refs.contains(*n)));
}

#[test]
fn later_axes_and_grids_are_numbered() {
    let (root, annotations) = build("<grid-axes/><grid-axes/><axes/><grid/>");
    assert_eq!(repeated(&root), Vec::<String>::new());
    let all = ids(&root);
    assert!(contains_all(
        &all,
        &[
            "ids-grid-axes-2",
            "ids-grid-2",
            "ids-axes-2",
            "ids-axes-3",
            "ids-grid-3"
        ]
    ));
    // the default annotations refer to ids that exist
    assert!(referenced(&annotations).iter().all(|r| all.contains(r)));
}

#[test]
fn grid_axes_with_a_handle() {
    let (root, annotations) = build(r#"<grid-axes at="frame"/>"#);
    let all = ids(&root);
    assert!(all.contains(&"ids-frame".to_string()));
    let refs = referenced(&annotations);
    assert!(refs.contains("ids-frame"));
    assert!(refs.iter().all(|r| all.contains(r)));
}

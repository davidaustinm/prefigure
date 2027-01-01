//! A publication file given as text, for a caller with no file system, mirroring
//! packages/tests/test_publication.py.

use prefig_core::engine::parse_publication;

fn children(text: &str) -> Vec<String> {
    let publication = parse_publication(text).unwrap().unwrap();
    let publication = publication.borrow();
    publication
        .children
        .iter()
        .map(|el| el.borrow().tag.clone())
        .collect()
}

#[test]
fn the_prefigure_element_is_found_with_or_without_a_namespace() {
    for text in [
        "<prefigure><graph/><macros/></prefigure>",
        r#"<prefigure xmlns="https://prefigure.org"><graph/><macros/></prefigure>"#,
        r#"<pf:prefigure xmlns:pf="https://prefigure.org"><pf:graph/><pf:macros/></pf:prefigure>"#,
        "<publication><prefigure><graph/><macros/></prefigure></publication>",
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<prefigure><!-- c --><graph/><macros/></prefigure>\n",
    ] {
        assert_eq!(children(text), ["graph", "macros"], "{text}");
    }
}

#[test]
fn blank_text_is_no_publication_file() {
    for text in ["", " \n "] {
        assert!(parse_publication(text).unwrap().is_none());
    }
}

#[test]
fn a_file_without_a_prefigure_element_is_ignored() {
    assert!(parse_publication("<publication/>").unwrap().is_none());
}

#[test]
fn malformed_text_is_an_error_that_names_the_publication_file() {
    let error = parse_publication("<prefigure><graph></prefigure>")
        .err()
        .unwrap();
    assert!(
        error.starts_with("PreFigure publication file is not well-formed XML: "),
        "{error}"
    );
}

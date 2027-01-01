//! `prefig validate` chooses the schema from the file, mirroring
//! tests/test_validate.py: a `<prefigure>` root holding no diagram is a
//! publication file, and anything else holds diagrams. Validation shells out
//! to `xmllint` or `jing`, so these tests do nothing when neither is installed.

use prefig_core::engine::validate_source;
use std::path::PathBuf;
use std::process::Command;

fn validator_installed() -> bool {
    ["xmllint", "jing"]
        .iter()
        .any(|program| Command::new(program).arg("--version").output().is_ok())
}

fn examples() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/examples")
}

/// Validate `contents` from a file of its own.
fn validate_text(name: &str, contents: &str) -> Result<(), String> {
    let path = std::env::temp_dir().join(format!("prefig-validate-{}-{name}", std::process::id()));
    std::fs::write(&path, contents).unwrap();
    let result = validate_source(path.to_str().unwrap());
    let _ = std::fs::remove_file(&path);
    result
}

#[test]
fn a_publication_file_is_validated_as_one() {
    if !validator_installed() {
        return;
    }
    let path = examples().join("publication/pf_publication.xml");
    assert_eq!(validate_source(path.to_str().unwrap()), Ok(()));
    let bad = r#"<prefigure><graph strok="green"/></prefigure>"#;
    assert!(validate_text("bad-publication.xml", bad).is_err());
}

#[test]
fn a_diagram_is_validated_as_one() {
    if !validator_installed() {
        return;
    }
    let path = examples().join("hand_crafted/tangent.xml");
    assert_eq!(validate_source(path.to_str().unwrap()), Ok(()));
    // a diagram default that would be fine in a publication file
    let bad = r#"<diagram dimensions="(100,100)"><coordinates bbox="(0,0,1,1)">
        <circle radius="1"/></coordinates></diagram>"#;
    assert!(validate_text("bad-diagram.xml", bad).is_err());
}

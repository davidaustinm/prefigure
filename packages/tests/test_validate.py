"""``prefig validate`` chooses the schema from the file.

A file whose root is a ``<prefigure>`` element holding no diagram is a
publication file, validated against ``pf_publication.rng``.  Anything else
holds diagrams, validated against ``pf_adapter.rng``, including a diagram
that PreTeXt wraps in a ``<prefigure>`` element.  Each is validated for SVG
and then tactile production, and a failure is logged with lxml's reasons.
The Rust port has the same tests (``prefig-core/tests/validate.rs``).
"""

import logging
from pathlib import Path

import pytest

from prefig import engine

EXAMPLES = Path(__file__).resolve().parent / "examples"

DIAGRAM = ('<diagram dimensions="(100,100)"><coordinates bbox="(0,0,1,1)">'
           '<circle center="(0,0)" radius="1"/></coordinates></diagram>')


def validate(tmp_path, caplog, contents):
    """Validate contents from a file; return the messages, in order."""
    path = tmp_path / "source.xml"
    path.write_text(contents)
    caplog.clear()
    with caplog.at_level(logging.INFO, logger="prefigure"):
        engine.validate_source(str(path))
    return [r.getMessage() for r in caplog.records]


def schema_used(messages):
    return messages[0].rsplit("/", 1)[-1]


def test_a_publication_file(tmp_path, caplog):
    contents = (EXAMPLES / "publication" / "pf_publication.xml").read_text()
    messages = validate(tmp_path, caplog, contents)
    assert schema_used(messages) == "pf_publication.rng"
    assert messages[1:] == [
        "Publication file is valid for SVG production",
        "Publication file is valid for tactile production",
    ]


def test_a_publication_file_in_the_prefigure_namespace(tmp_path, caplog):
    # as PreTeXt writes one, with a tactile version of an attribute
    messages = validate(tmp_path, caplog, (
        '<prefigure xmlns="https://prefigure.org">'
        '<circle stroke="green" tactile-stroke="black"/></prefigure>'))
    assert messages[1:] == [
        "Publication file is valid for SVG production",
        "Publication file is valid for tactile production",
    ]


def test_an_invalid_publication_file_says_why(tmp_path, caplog):
    messages = validate(tmp_path, caplog,
                        '<prefigure>\n  <graph strok="green"/>\n</prefigure>')
    assert "Publication file failed validation for SVG production" in messages
    assert "  line 2: Invalid attribute strok for element graph" in messages


@pytest.mark.parametrize("contents", [
    DIAGRAM,
    f'<prefigure xmlns="https://prefigure.org">{DIAGRAM}</prefigure>',
], ids=["diagram", "diagram-wrapped-by-pretext"])
def test_a_diagram(tmp_path, caplog, contents):
    messages = validate(tmp_path, caplog, contents)
    assert schema_used(messages) == "pf_adapter.rng"
    assert messages[1:] == [
        "Diagram is valid for SVG production",
        "Diagram is valid for tactile production",
    ]


def test_a_default_is_not_a_diagram_element(tmp_path, caplog):
    # fine in a publication file, but a circle in a diagram needs a center
    messages = validate(tmp_path, caplog, DIAGRAM.replace('center="(0,0)" ', ''))
    assert "Diagram failed validation for SVG production" in messages

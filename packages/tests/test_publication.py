"""A publication file given to ``build_from_string`` as text.

``prefig build`` finds ``pf_publication.xml`` on disk; a page has no disk, so the
playground passes what the file says. The Rust port does the same
(``prefig-core/tests/publication.rs`` and ``prefig-wasm/tests/publication.test.ts``).
These diagrams have no labels, so the tests don't depend on fonts or MathJax.
"""

import logging
import sys
import types

import lxml.etree as ET
import pytest

from prefig import engine
from prefig.core import label_tools

DIAGRAM = """
<diagram dimensions="(100,100)" margins="5">
  <coordinates bbox="(0,0,4,4)">
    <line p1="(0,0)" p2="(4,4)"/>
  </coordinates>
</diagram>"""

LINE = '<line stroke="green"/>'


def strokes(publication=None, source=DIAGRAM):
    svg, _ = engine.build_from_string("svg", source, "pf_cli", publication)
    return [el.get("stroke") for el in ET.fromstring(svg).iter() if el.get("stroke")]


@pytest.mark.parametrize(
    "publication",
    [
        f"<prefigure>{LINE}</prefigure>",
        f'<prefigure xmlns="https://prefigure.org">{LINE}</prefigure>',
        '<pf:prefigure xmlns:pf="https://prefigure.org"><pf:line stroke="green"/></pf:prefigure>',
        f"<publication><prefigure>{LINE}</prefigure></publication>",
        f'<?xml version="1.0" encoding="UTF-8"?>\n<prefigure><!-- c -->{LINE}</prefigure>\n',
    ],
)
def test_its_settings_apply_to_the_diagram(publication):
    assert strokes(publication) == ["green"]


@pytest.mark.parametrize("publication", [None, "", " \n ", "<publication/>"])
def test_there_may_be_none(publication):
    assert strokes(publication) == strokes()
    assert "green" not in strokes(publication)


def test_the_diagram_overrides_it():
    source = DIAGRAM.replace("<line ", '<line stroke="red" ')
    assert strokes(f"<prefigure>{LINE}</prefigure>", source) == ["red"]


def test_elements_inside_a_setting_lose_their_namespace_too():
    publication = """
<pf:prefigure xmlns:pf="https://prefigure.org">
  <pf:define-palette name="mine"><pf:color name="blue" value="#123456"/></pf:define-palette>
  <pf:palette name="mine"/>
</pf:prefigure>"""
    source = DIAGRAM.replace("<line ", '<line stroke="blue" ')
    assert strokes(publication, source) == ["#123456"]


def test_malformed_text_is_an_error_that_names_the_publication_file():
    with pytest.raises(
        ValueError, match="^PreFigure publication file is not well-formed XML: "
    ):
        strokes("<prefigure><line></prefigure>")
    with pytest.raises(ValueError, match="^PreFigure source is not well-formed XML: "):
        strokes("<prefigure/>", "<diagram>")


def test_a_source_may_declare_its_encoding():
    source = '<?xml version="1.0" encoding="UTF-8"?>' + DIAGRAM
    assert strokes(source=source) == strokes()


@pytest.fixture
def browser(monkeypatch):
    """The page's API, which a `pyodide` build imports."""
    api = types.ModuleType("prefigBrowserApi")
    monkeypatch.setitem(sys.modules, "prefigBrowserApi", api)
    return api


def test_macros_go_to_the_page(browser):
    received = []
    browser.addMacros = received.append
    publication = r"<prefigure><macros>\newcommand{\R}{\mathbb{R}} a &lt; b</macros></prefigure>"
    engine.build_from_string("svg", DIAGRAM, "pyodide", publication)
    assert received == [r"\newcommand{\R}{\mathbb{R}} a < b"]


def test_a_page_may_have_no_use_for_macros(browser):
    label_tools.PyodideMathLabels("svg").add_macros(r"\newcommand{\R}{\mathbb{R}}")


def test_a_page_has_files_but_no_directories(browser, tmp_path, monkeypatch, caplog):
    monkeypatch.chdir(tmp_path)
    (tmp_path / "t.csv").write_text("a,b\n1,2\n3,4\n")
    source = DIAGRAM.replace(
        '<line p1="(0,0)" p2="(4,4)"/>',
        '<read filename="t.csv" name="t"/><scatter data="t" x="a" y="b"/>',
    )
    publication = '<prefigure><directories data="../data"/></prefigure>'
    with caplog.at_level(logging.ERROR, logger="prefigure"):
        svg, _ = engine.build_from_string("svg", source, "pyodide", publication)
    assert [r.getMessage() for r in caplog.records if r.levelno >= logging.ERROR] == []
    assert svg.count("<circle") == 2

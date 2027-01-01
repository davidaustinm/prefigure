"""Defaults in a publication file that apply styles.

A default such as ``<graph apply-styles="dashed"/>`` has its styles replaced
by the attributes they supply once every style is defined, so it works like
a default that gives those attributes itself.  An element's own attributes
and styles come first, then the default's own attributes, then the
attributes of the default's styles.  The Rust port has the same tests
(``prefig-core/tests/default_styles.rs``).  Only the label test draws text,
and it checks the color, not where the text goes.
"""

import importlib

import lxml.etree as ET

from prefig.core import parse, user_namespace

SVG = "{http://www.w3.org/2000/svg}"

PUBLICATION = """
<prefigure>
  <define-style name="dashed" dash="5 5" stroke="red"/>
  <define-style name="thick" thickness="6" stroke="purple"/>
  <graph apply-styles="dashed"/>
  <circle stroke="green" apply-styles="dashed"/>
  <line apply-styles="late"/>
  <define-style name="late" stroke="orange"/>
  <label apply-styles="loud"/>
  <define-style name="loud" color="red" font-size="20"/>
</prefigure>"""


def build(body, source_styles=""):
    """Build `body` with PUBLICATION; return the SVG root."""
    importlib.reload(user_namespace)
    source = f"""
<diagram dimensions="(100,100)" margins="5">
  {source_styles}
  <definition>f(x)=x</definition>
  <coordinates bbox="(0,0,4,4)">{body}</coordinates>
</diagram>"""
    svg, _ = parse.mk_diagram(
        ET.fromstring(source), "svg", ET.fromstring(PUBLICATION),
        "styles-test", False, None, "pf_cli", None, return_string=True,
    )
    return ET.fromstring(svg)


def stroked_path(root):
    """The stroke, dash pattern and width of the one stroked path or line."""
    paths = [el for el in root.iter(SVG + "path", SVG + "line")
             if el.get("stroke") not in (None, "none")]
    assert len(paths) == 1
    path = paths[0]
    return (path.get("stroke"), path.get("stroke-dasharray"),
            path.get("stroke-width"))


def test_a_default_applies_its_style():
    root = build('<graph function="f"/>')
    assert stroked_path(root)[:2] == ("red", "5 5")


def test_an_explicit_attribute_beats_the_default_style():
    root = build('<graph function="f" stroke="blue"/>')
    assert stroked_path(root)[:2] == ("blue", "5 5")


def test_an_element_style_beats_the_default_style():
    root = build('<graph function="f" apply-styles="thick"/>')
    assert stroked_path(root) == ("purple", "5 5", "6")


def test_the_default_attributes_beat_its_style():
    root = build('<circle center="(2,2)" radius="1"/>')
    assert stroked_path(root)[:2] == ("green", "5 5")


def test_a_style_defined_after_the_default():
    root = build('<line p1="(0,0)" p2="(4,4)"/>')
    assert stroked_path(root)[0] == "orange"


def test_a_source_style_beats_the_publication_style():
    root = build('<graph function="f"/>',
                 '<define-style name="dashed" dash="2 2" stroke="teal"/>')
    assert stroked_path(root)[:2] == ("teal", "2 2")


def test_a_label_default_applies_its_style():
    root = build('<label anchor="(2,2)">A</label>')
    assert [(el.get("fill"), el.get("font-size"))
            for el in root.iter(SVG + "text")] == [("red", "20")]


def test_a_label_inside_another_element_gets_the_default_style():
    # such a label gets its defaults after its own styles are applied
    root = build('<point p="(1,1)">B</point>')
    assert [(el.get("fill"), el.get("font-size"))
            for el in root.iter(SVG + "text")] == [("red", "20")]

"""Color palettes chosen and defined in a publication file.

A publication file can define palettes with ``<define-palette>`` and choose a
default with ``<palette>``, which applies when ``<diagram>`` has no
``@palette``. The palette pass itself is covered by the
``hand_crafted/palette`` snapshot; these tests build small diagrams without
labels, so they don't depend on fonts or MathJax.
"""

import importlib

import lxml.etree as ET
import pytest

from prefig.core import palettes, parse, user_namespace

PF_NS = "https://prefigure.org"


def build(diagram_source, publication_source=None, format="svg"):
    """Build a diagram with an optional publication file; return the SVG root."""
    importlib.reload(user_namespace)
    diagram = ET.fromstring(diagram_source)
    publication = None
    if publication_source is not None:
        publication = ET.fromstring(publication_source)
        # parse.parse strips namespaces from the publication's children
        for child in publication:
            if child.tag is not ET.Comment:
                child.tag = ET.QName(child).localname
    svg, _ = parse.mk_diagram(
        diagram, format, publication, "palette-test", False, None,
        "pf_cli", None, return_string=True,
    )
    return ET.fromstring(svg)


def strokes(root):
    """Every stroke in the SVG, in document order.

    <line> already turns gray into #777 (utilities.get_color), whatever the
    palette.
    """
    return [el.get("stroke") for el in root.iter() if el.get("stroke") is not None]


def diagram(palette=None):
    attr = f' palette="{palette}"' if palette is not None else ""
    return f"""
<diagram dimensions="(100,100)" margins="5"{attr}>
  <coordinates bbox="(0,0,4,4)">
    <line p1="(0,0)" p2="(4,4)" stroke="blue"/>
    <line p1="(0,1)" p2="(4,1)" stroke="gray"/>
    <line p1="(0,2)" p2="(4,2)" stroke="highlight"/>
  </coordinates>
</diagram>"""


def test_publication_palette_is_the_default():
    pub = '<prefigure><palette name="okabe-ito"/></prefigure>'
    assert strokes(build(diagram(), pub)) == ["#0072B2", "#777", "highlight"]


def test_author_palette_overrides_publication():
    pub = '<prefigure><palette name="okabe-ito"/></prefigure>'
    assert strokes(build(diagram("svg"), pub)) == ["blue", "#777", "highlight"]


def test_define_palette_extends_a_builtin():
    pub = f"""
<pf:prefigure xmlns:pf="{PF_NS}">
  <pf:define-palette name="Mine" extends="okabe-ito">
    <pf:color name="blue" value="#112233"/>
    <pf:color name="Highlight" value="#CC79A7"/>
  </pf:define-palette>
  <pf:palette name="mine"/>
</pf:prefigure>"""
    # blue and highlight come from the definition, gray from okabe-ito
    assert strokes(build(diagram(), pub)) == ["#112233", "#777", "#CC79A7"]


def test_define_palette_without_extends_has_only_its_colors():
    pub = """
<prefigure>
  <define-palette name="mine">
    <color name="highlight" value="#CC79A7"/>
  </define-palette>
</prefigure>"""
    assert strokes(build(diagram("mine"), pub)) == ["blue", "#777", "#CC79A7"]


def test_define_palette_extends_an_earlier_definition():
    pub = """
<prefigure>
  <define-palette name="base" extends="tol">
    <color name="highlight" value="#CC79A7"/>
  </define-palette>
  <define-palette name="mine" extends="base">
    <color name="blue" value="#112233"/>
  </define-palette>
  <palette name="mine"/>
</prefigure>"""
    assert strokes(build(diagram(), pub)) == ["#112233", "#777", "#CC79A7"]


def test_unknown_base_still_defines_the_palette(caplog):
    pub = """
<prefigure>
  <define-palette name="mine" extends="nope">
    <color name="highlight" value="#CC79A7"/>
  </define-palette>
</prefigure>"""
    assert strokes(build(diagram("mine"), pub)) == ["blue", "#777", "#CC79A7"]
    assert "extends an unknown palette" in caplog.text


def test_palette_elements_are_not_element_defaults():
    # <palette> and <define-palette> must not be treated as defaults for
    # elements of the same name
    pub = """
<prefigure>
  <define-palette name="mine"/>
  <palette name="mine"/>
</prefigure>"""
    from prefig.core import diagram as diagram_module

    importlib.reload(user_namespace)
    publication = ET.fromstring(pub)
    diag = diagram_module.Diagram(
        ET.fromstring(diagram()), "palette-test", None, "svg", None,
        publication, False, "pf_cli", None,
    )
    assert "palette" not in diag.defaults
    assert "define-palette" not in diag.defaults
    assert diag.palette_name == "mine"


def test_tactile_ignores_the_palette():
    pub = '<prefigure><palette name="okabe-ito"/></prefigure>'
    assert "#0072B2" not in strokes(build(diagram(), pub, format="tactile"))


def test_builtin_palettes_are_not_changed_by_definitions():
    available = palettes.builtin_palettes()
    palettes.define_palette(
        ET.fromstring('<define-palette name="okabe-ito"><color name="blue" value="#000"/></define-palette>'),
        available,
    )
    assert available["okabe-ito"] == {"blue": "#000"}
    assert palettes.palettes["okabe-ito"]["blue"] == "#0072B2"


def test_grayscale_palette():
    pub = '<prefigure><palette name="grayscale"/></prefigure>'
    assert strokes(build(diagram(), pub)) == ["#333", "#777", "highlight"]
    gray = palettes.palettes["grayscale"]
    assert [gray[c] for c in ("blue", "orange", "red", "green", "lightgray")] == [
        "#333", "#555", "#777", "#aaa", "#ccc",
    ]
    assert "purple" not in gray

"""A legend's key for a curve is an SVG line.

So it takes the SVG versions of the curve's attributes, as ``get_1d_attr``
gives them: ``thickness`` becomes ``stroke-width``, ``dash`` becomes
``stroke-dasharray``, and a color name such as ``gray`` is converted.  Every
key is drawn with the same width.  The Rust port has the same test
(``prefig-core/tests/legend.rs``).  The labels are plain text, and the test
checks only the keys, so it doesn't depend on fonts.
"""

import importlib

import lxml.etree as ET

from prefig.core import parse, user_namespace

SVG = "{http://www.w3.org/2000/svg}"

SOURCE = """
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
</diagram>"""


def keys():
    """The attributes of the legend's key lines, in order."""
    importlib.reload(user_namespace)
    svg, _ = parse.mk_diagram(
        ET.fromstring(SOURCE), "svg", None, "legend-test", False, None,
        "pf_cli", None, return_string=True,
    )
    root = ET.fromstring(svg)
    return [dict(line.attrib) for line in root.iter(SVG + "line")
            if line.get("stroke") is not None and line.get("id") is None]


def test_a_key_takes_the_svg_attributes_of_its_curve():
    solid, dashed = keys()
    assert solid["stroke"] == "blue"
    assert "stroke-dasharray" not in solid
    assert dashed["stroke"] == "#777"
    assert dashed["stroke-dasharray"] == "8 4"
    for key in (solid, dashed):
        assert key["stroke-width"] == "2"
        assert "thickness" not in key and "dash" not in key

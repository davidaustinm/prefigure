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
    # grayscale maps every common hue, though some grays are close
    gray = palettes.palettes["grayscale"]
    assert [gray[c] for c in palettes.COMMON_HUES] == [
        "#333", "#777", "#aaa", "#555", "#444", "#bbb", "#999",
    ]
    assert gray["lightgray"] == "#ccc"


# The 147 SVG 1.1 color keywords
SVG_COLOR_NAMES = set("""
    aliceblue antiquewhite aqua aquamarine azure beige bisque black
    blanchedalmond blue blueviolet brown burlywood cadetblue chartreuse
    chocolate coral cornflowerblue cornsilk crimson cyan darkblue
    darkcyan darkgoldenrod darkgray darkgreen darkgrey darkkhaki
    darkmagenta darkolivegreen darkorange darkorchid darkred darksalmon
    darkseagreen darkslateblue darkslategray darkslategrey darkturquoise
    darkviolet deeppink deepskyblue dimgray dimgrey dodgerblue firebrick
    floralwhite forestgreen fuchsia gainsboro ghostwhite gold goldenrod
    gray green greenyellow grey honeydew hotpink indianred indigo ivory
    khaki lavender lavenderblush lawngreen lemonchiffon lightblue
    lightcoral lightcyan lightgoldenrodyellow lightgray lightgreen
    lightgrey lightpink lightsalmon lightseagreen lightskyblue
    lightslategray lightslategrey lightsteelblue lightyellow lime
    limegreen linen magenta maroon mediumaquamarine mediumblue
    mediumorchid mediumpurple mediumseagreen mediumslateblue
    mediumspringgreen mediumturquoise mediumvioletred midnightblue
    mintcream mistyrose moccasin navajowhite navy oldlace olive
    olivedrab orange orangered orchid palegoldenrod palegreen
    paleturquoise palevioletred papayawhip peachpuff peru pink plum
    powderblue purple red rosybrown royalblue saddlebrown salmon
    sandybrown seagreen seashell sienna silver skyblue slateblue
    slategray slategrey snow springgreen steelblue tan teal thistle
    tomato turquoise violet wheat white whitesmoke yellow yellowgreen
""".split())


def test_every_palette_name_is_an_svg_color():
    # switching back to the svg palette must leave valid colors
    assert len(SVG_COLOR_NAMES) == 147
    for name, palette in palettes.palettes.items():
        for color in palette:
            assert color in SVG_COLOR_NAMES, f"{name}: {color}"


def test_common_names_are_svg_colors():
    for color in palettes.COMMON_HUES + palettes.COMMON_NEUTRALS:
        assert color in SVG_COLOR_NAMES, color


def test_okabe_ito_maps_every_common_hue():
    okabe_ito = palettes.palettes["okabe-ito"]
    assert all(hue in okabe_ito for hue in palettes.COMMON_HUES)


def test_common_hues_stay_distinct():
    # within a palette, different common hues give different colors, so a
    # diagram keeps its distinctions under any palette (grayscale has too
    # few usable grays for this)
    for name, palette in palettes.palettes.items():
        if name == "grayscale":
            continue
        mapped = [palette[hue] for hue in palettes.COMMON_HUES if hue in palette]
        assert len(mapped) == len(set(mapped)), name


def test_palette_coverage():
    # the common hues each palette leaves to their SVG colors
    missing = {
        name: [hue for hue in palettes.COMMON_HUES if hue not in palette]
        for name, palette in palettes.palettes.items()
        if name != "svg"
    }
    assert missing == {
        "okabe-ito": [],
        "tol": ["orange"],
        "ibm": ["green", "skyblue"],
        "grayscale": [],
    }

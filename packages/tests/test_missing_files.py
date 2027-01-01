"""A file a diagram needs but can't use: drawing continues after the message.

``<read>``, ``<scatter>``, ``<histogram>`` and ``<image>`` log what went wrong
and return, so the elements after them are still drawn. The Rust port does
the same (``prefig-core/tests/files.rs``). These diagrams have no labels, so
the tests don't depend on fonts or MathJax.
"""

import base64
import importlib
import logging

import lxml.etree as ET
import pytest

from prefig.core import parse, user_namespace

# A 1x1 png
PNG = base64.b64decode(
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII="
)

# Drawn after the element being tested; it should always be there.
AFTER = '<rectangle id="after" lower-left="(1,1)" dimensions="(1,1)"/>'

READ = '<read filename="t.csv" name="t"/>'
SCATTER = '<scatter data="t" x="a" y="b"/>'


def image(source):
    return f'<image source="{source}"><circle center="(0,0)" radius="1"/></image>'


@pytest.fixture(autouse=True)
def in_tmp_path(tmp_path, monkeypatch):
    """Run each test in an empty folder, so a file is there only if the test writes it."""
    monkeypatch.chdir(tmp_path)


def build(body, caplog):
    """Build `body` in a diagram; return the SVG root and the logged errors."""
    importlib.reload(user_namespace)
    source = f"""
<diagram dimensions="(100,100)" margins="5">
  <coordinates bbox="(0,0,10,10)">{body}{AFTER}</coordinates>
</diagram>"""
    caplog.clear()
    with caplog.at_level(logging.ERROR, logger="prefigure"):
        svg, _ = parse.mk_diagram(
            ET.fromstring(source), "svg", None, "files-test", False, None,
            "pf_cli", None, return_string=True,
        )
    errors = [r.getMessage() for r in caplog.records if r.levelno >= logging.ERROR]
    return ET.fromstring(svg), errors


def count(root, tag):
    return sum(1 for el in root.iter() if ET.QName(el).localname == tag)


def drew_after(root):
    return any("after" in el.get("id", "") for el in root.iter())


def test_a_table_is_read(tmp_path, caplog):
    (tmp_path / "t.csv").write_text("a,b\n1,2\n3,4\n")
    root, errors = build(READ + SCATTER, caplog)
    assert errors == []
    assert count(root, "circle") == 2
    assert drew_after(root)


@pytest.mark.parametrize(
    "csv, points",
    [
        ("a,b\n1, 2\n 3 ,4\n", ["15.0,85.0", "35.0,65.0"]),
        ("a,b\n1_0,2\n", ["105.0,85.0"]),
        ("a,b,s\n1,2,it's\n3,4,x\n", ["15.0,85.0", "35.0,65.0"]),
        ("a,b,s\n1,2,x'\n3,4,x\n", ["15.0,85.0", "35.0,65.0"]),
        ("a,b,s\n1,2,'x, y'\n3,4,x\n", ["15.0,85.0", "35.0,65.0"]),
        ("a,s,b\n1,'it''s,\n',2\n3,x,4\n", ["15.0,85.0", "35.0,65.0"]),
        ("a,s,b\n1,'x'y,2\n3,'x'y'z',4\n", ["15.0,85.0", "35.0,65.0"]),
        ("a,b\r\n1,2\r\n3,4\r\n", ["15.0,85.0", "35.0,65.0"]),
        ("a,b\r1,2\r3,4", ["15.0,85.0", "35.0,65.0"]),
        # blank lines are skipped, wherever they are
        ("a,b\n1,2\n\n3,4\n", ["15.0,85.0", "35.0,65.0"]),
        ("\na,b\n\n1,2\n3,4\n\n\n", ["15.0,85.0", "35.0,65.0"]),
        ("a,b\r\n1,2\r\n\r\n3,4\r\n", ["15.0,85.0", "35.0,65.0"]),
    ],
)
def test_a_table_is_read_as_csv_and_float_do(csv, points, tmp_path, caplog):
    """The Rust port has its own csv reader, tested with these same files."""
    (tmp_path / "t.csv").write_bytes(csv.encode())
    root, errors = build(READ + SCATTER, caplog)
    assert errors == []
    circles = [el for el in root.iter() if ET.QName(el).localname == "circle"]
    assert [f"{el.get('cx')},{el.get('cy')}" for el in circles] == points


@pytest.mark.parametrize("csv", [
    "a,b\n1,2\n2\n3,4\n",       # a row with too few values
    "a,b\n1,2\n2,NA\n3,4\n",    # a value that isn't a number
])
def test_a_row_without_a_number_loses_only_its_point(csv, tmp_path, caplog):
    """The column keeps its other numbers, so only that row's point is lost,
    as in the Rust port."""
    (tmp_path / "t.csv").write_bytes(csv.encode())
    root, errors = build(READ + SCATTER, caplog)
    circles = [el for el in root.iter() if ET.QName(el).localname == "circle"]
    assert [f"{el.get('cx')},{el.get('cy')}" for el in circles] == [
        "15.0,85.0", "35.0,65.0"]
    assert errors == ["Error in <point> defining p=point"]
    assert drew_after(root)


def test_a_missing_table_leaves_the_rest_of_the_diagram(caplog):
    root, errors = build(READ + SCATTER, caplog)
    assert errors == [
        "Unable to read the data file t.csv",
        "A <scatter> @data must name a data table",
    ]
    assert count(root, "circle") == 0
    assert drew_after(root)


def test_a_table_that_is_not_utf8(tmp_path, caplog):
    (tmp_path / "t.csv").write_bytes(b"a,b\n\xff,2\n")
    root, errors = build(READ, caplog)
    assert errors == ["The data file t.csv is not UTF-8 text"]
    assert drew_after(root)


def test_a_histogram_of_a_missing_table(caplog):
    root, errors = build(READ + '<histogram data="t[\'a\']"/>', caplog)
    assert errors[0] == "Unable to read the data file t.csv"
    assert "Error in <histogram> parsing data=t['a']" in errors
    assert drew_after(root)


def test_a_picture_is_read(tmp_path, caplog):
    (tmp_path / "p.png").write_bytes(PNG)
    root, errors = build(image("p.png"), caplog)
    assert errors == []
    assert count(root, "image") == 1
    assert drew_after(root)


def test_a_missing_picture_leaves_the_rest_of_the_diagram(caplog):
    root, errors = build(image("p.png"), caplog)
    assert errors == ["Unable to read the image file p.png"]
    assert count(root, "image") == 0
    assert drew_after(root)


def test_a_missing_svg_picture(caplog):
    root, errors = build(image("p.svg"), caplog)
    assert errors == ["Unable to read the image file p.svg"]
    assert count(root, "foreignObject") == 0
    assert drew_after(root)


def test_an_svg_picture_that_is_not_utf8(tmp_path, caplog):
    (tmp_path / "p.svg").write_bytes(b"<svg>\xff</svg>")
    root, errors = build(image("p.svg"), caplog)
    assert errors == ["The image file p.svg is not UTF-8 text"]
    assert count(root, "foreignObject") == 0
    assert drew_after(root)


def test_an_svg_picture_that_does_not_parse(tmp_path, caplog):
    (tmp_path / "p.svg").write_text("<svg>")
    root, errors = build(image("p.svg"), caplog)
    assert errors == ["Unable to parse the SVG image p.svg"]
    assert count(root, "foreignObject") == 0
    assert drew_after(root)

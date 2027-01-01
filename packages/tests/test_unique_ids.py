"""No id is repeated in a diagram.

A repeated id makes an EPUB invalid, and a reference to it, from an
annotation or a ``<use>``, can find the wrong element.  Three things used to
repeat one: a label copying the id of the point, vector, line or angle marker
it labels; a triangle's polygon copying the triangle's id; and the fixed ids
``axes``, ``grid`` and ``grid-axes`` in a diagram with more than one.  The
first of each now keeps its name, so annotations can refer to it, and later
ones are numbered from 2.  The Rust port has the same tests
(``prefig-core/tests/unique_ids.rs``), and its snapshot comparison checks the
corpus.
"""

import collections
import importlib
from pathlib import Path

import lxml.etree as ET
import pytest

from prefig.core import parse, user_namespace

SNAPSHOTS = sorted((Path(__file__).resolve().parent / "snapshots" / "examples").glob("*/*.svg"))


def repeated_ids(root):
    counts = collections.Counter(
        el.get("id") for el in root.iter() if isinstance(el.tag, str) and el.get("id")
    )
    return sorted(id for id, n in counts.items() if n > 1)


@pytest.mark.parametrize("path", SNAPSHOTS, ids=lambda p: f"{p.parent.name}/{p.stem}")
def test_no_snapshot_repeats_an_id(path):
    assert repeated_ids(ET.parse(str(path))) == []


def build(body):
    """Build body in a diagram; return the SVG root and the annotations."""
    importlib.reload(user_namespace)
    # default annotations, such as those of <grid-axes>, are added only to
    # a diagram with annotations of its own
    source = f"""
<diagram dimensions="(200,200)" margins="5">
  <coordinates bbox="(-4,-4,4,4)">{body}</coordinates>
  <annotations>
    <annotation ref="figure" text="A test diagram"/>
  </annotations>
</diagram>"""
    svg, annotations = parse.mk_diagram(
        ET.fromstring(source), "svg", None, "ids", False, None, "pf_cli", None,
        return_string=True,
    )
    return ET.fromstring(svg), ET.fromstring(annotations) if annotations else None


def ids(root):
    return {el.get("id") for el in root.iter() if isinstance(el.tag, str) and el.get("id")}


def referenced(annotations):
    """Every SVG id the written annotations name."""
    names = {a.get("id") for a in annotations.iter("annotation")}
    for tag in ("active", "passive", "grouped"):
        names |= {el.text for el in annotations.iter(tag)}
    return names


def test_a_label_does_not_repeat_its_objects_id():
    root, _ = build('<point at="P" p="(1,1)">P</point>'
                    '<vector at="v" v="(2,1)">v</vector>'
                    '<triangle at="T" vertices="((0,0),(2,0),(0,2))"/>')
    assert repeated_ids(root) == []
    assert {"ids-P", "ids-v", "ids-T"} <= ids(root)


def test_the_first_axes_and_grid_keep_their_names():
    root, annotations = build("<grid-axes/>")
    assert {"ids-grid-axes", "ids-grid", "ids-axes"} <= ids(root)
    assert {"ids-grid-axes", "ids-grid", "ids-axes"} <= referenced(annotations)


def test_later_axes_and_grids_are_numbered():
    root, annotations = build("<grid-axes/><grid-axes/><axes/><grid/>")
    assert repeated_ids(root) == []
    assert {"ids-grid-axes-2", "ids-grid-2", "ids-axes-2",
            "ids-axes-3", "ids-grid-3"} <= ids(root)
    # the default annotations refer to ids that exist
    assert referenced(annotations) <= ids(root)


def test_grid_axes_with_a_handle():
    root, annotations = build('<grid-axes at="frame"/>')
    assert "ids-frame" in ids(root)
    assert "ids-frame" in referenced(annotations)
    assert referenced(annotations) <= ids(root)

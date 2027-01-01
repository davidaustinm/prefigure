"""The schema for publication files, ``pf_publication.rnc``.

Its defaults are generated from the diagram schema by
``helpers/generate_publication_schema.py``, so one test checks that the
generated section is current.  The rest validate with lxml, as
``prefig validate`` does: the template ``prefig new`` copies and every
publication file in the corpus are valid, and a default accepts the
attributes its element accepts, all optional, with no content.
"""

import shutil
import subprocess
from pathlib import Path

import lxml.etree as ET
import pytest

from helpers import generate_publication_schema as generator

TESTS_DIR = Path(__file__).resolve().parent
SCHEMA_DIR = generator.SCHEMA_DIR
TEMPLATE = SCHEMA_DIR.parent / "template" / "pf_publication.xml"


@pytest.fixture(scope="module")
def schema():
    return ET.RelaxNG(file=str(SCHEMA_DIR / "pf_publication.rng"))


def valid(schema, content):
    return schema.validate(ET.fromstring(f"<prefigure>{content}</prefigure>"))


def test_generated_defaults_are_current():
    text = generator.PUBLICATION_RNC.read_text()
    generated = generator.generate(generator.Schema(generator.DIAGRAM_RNG))
    assert generator.updated(text, generated) == text, (
        "run tests/helpers/generate_publication_schema.py, then trang"
    )


@pytest.mark.skipif(shutil.which("trang") is None, reason="needs trang")
def test_rng_matches_rnc(tmp_path):
    for name in ("pf_schema.rnc", "pf_publication.rnc"):
        shutil.copy(SCHEMA_DIR / name, tmp_path)
    subprocess.run(["trang", "pf_publication.rnc", "pf_publication.rng"],
                   cwd=tmp_path, check=True)
    for name in ("pf_schema.rng", "pf_publication.rng"):
        assert (tmp_path / name).read_bytes() == (SCHEMA_DIR / name).read_bytes(), name


@pytest.mark.parametrize(
    "path",
    [TEMPLATE] + sorted((TESTS_DIR / "examples").glob("*/pf_publication.xml")),
    ids=lambda p: str(p.relative_to(SCHEMA_DIR.parents[2])),
)
def test_publication_files_are_valid(schema, path):
    assert schema.validate(ET.parse(str(path))), schema.error_log


@pytest.mark.parametrize("content", [
    # defaults need none of the attributes required in a diagram
    '<graph stroke="green"/>',
    '<circle stroke="green"/>',
    '<label color="red" font-size="20"/>',
    '<coordinates bbox="(0,0,1,1)"/>',
    # a default may apply a style
    '<define-style name="s" stroke="red"/><graph apply-styles="s"/>',
    # everything else a publication file holds
    '<define-palette name="m" extends="okabe-ito">'
    '<color name="h" value="#CC79A7"/></define-palette>'
    '<define-palette name="empty"/><palette name="m"/>',
    '<macros>\\newcommand{\\R}{\\mathbb{R}}</macros><directories data="data"/>',
    '',
])
def test_valid_content(schema, content):
    assert valid(schema, content)


@pytest.mark.parametrize("content", [
    '<graph strok="green"/>',                          # not an attribute of graph
    '<graph closed="maybe"/>',                         # not a value of closed
    '<label color="red">Hi</label>',                   # a default has no content
    '<graph stroke="red"><label>x</label></graph>',
    '<palette name="a"/><palette name="b"/>',          # at most one palette
    '<palette/>',
    '<define-palette name="m"><color name="h"/></define-palette>',
    '<define-palette><color name="h" value="red"/></define-palette>',
    '<define-style stroke="red"/>',
    '<definition>a=1</definition>',                    # not a default
    '<external-root name="data"/>',                    # deprecated
    '<bogus/>',
])
def test_invalid_content(schema, content):
    assert not valid(schema, content)

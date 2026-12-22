import logging

log = logging.getLogger('prefigure')

# A palette maps color names to color values.  The palette named in the
# @palette attribute of <diagram> is applied to the finished SVG: every
# stroke and fill, and every color in a style attribute, whose value is
# one of the palette's names is replaced by the palette's value.  Names
# that aren't in the palette keep their usual SVG meaning, as does
# everything else (hex values, currentColor, context-stroke, none,
# url(#...)).
#
# The default palette, "svg", changes nothing.  Each of the others focuses
# on a handful of colors that are distinguishable by people with color
# vision deficiencies, plus grays.
#
# The palettes share a common set of color names, so that a diagram using
# only these names can be drawn with any palette.  The hues are named
# after the Okabe-Ito colors, which the okabe-ito palette maps in full;
# the other palettes map as many as they can, and a name a palette doesn't
# map keeps its SVG color.  Within each palette but grayscale, different
# common names give different colors.
#
# A palette may also give colors that don't fit the common set their own
# names.  Every name in every palette is an SVG color name, so switching
# back to svg, or to a palette without that name, still gives a valid
# color.
#
# Names are matched without regard to case, as in SVG.

DEFAULT_PALETTE = 'svg'

# the common color names: hues, then neutrals
COMMON_HUES = ['blue', 'red', 'green', 'orange', 'purple', 'yellow', 'skyblue']
COMMON_NEUTRALS = ['black', 'white', 'gray', 'grey', 'lightgray',
                   'lightgrey', 'darkgray', 'darkgrey']

# the grays PreFigure already uses (see utilities.colors), so that gray
# means the same thing whatever palette is active.  Black and white keep
# their SVG values.
_grays = {
    'gray': '#777',
    'grey': '#777',
    'lightgray': '#ccc',
    'lightgrey': '#ccc',
    'darkgray': '#333',
    'darkgrey': '#333',
}

# Okabe and Ito, "Color Universal Design" (2002).  Its seven colors (plus
# black) are the common hues.
_okabe_ito = {
    'blue': '#0072B2',
    'red': '#D55E00',       # vermillion
    'green': '#009E73',     # bluish green
    'orange': '#E69F00',
    'purple': '#CC79A7',    # reddish purple
    'yellow': '#F0E442',
    'skyblue': '#56B4E9',
}

# Paul Tol's "muted" scheme.  It has no orange, so orange keeps its SVG
# color.  Its teal and wine don't fit the common set, so they have their
# own names.
_tol = {
    'blue': '#332288',      # indigo
    'red': '#CC6677',       # rose
    'green': '#117733',
    'purple': '#AA4499',
    'yellow': '#DDCC77',    # sand
    'skyblue': '#88CCEE',   # cyan
    'teal': '#44AA99',
    'mediumvioletred': '#882255',   # wine
}

# IBM Design Library.  It has five colors, with no green or sky blue, so
# those keep their SVG colors.
_ibm = {
    'blue': '#648FFF',      # ultramarine
    'red': '#DC267F',       # magenta
    'orange': '#FE6100',
    'purple': '#785EF0',    # indigo
    'yellow': '#FFB000',    # gold
}

# Grays for print.  Thin lines stay distinguishable at only a few gray
# levels, so some hues get close or equal grays (red and gray are both
# #777); the most-used hues get the widest spread.  Light fills such as
# lightgray stay light.  Use styles with different dash patterns as well
# to tell curves apart.
_grayscale = {
    'blue': '#333',
    'purple': '#444',
    'orange': '#555',
    'red': '#777',
    'skyblue': '#999',
    'green': '#aaa',
    'yellow': '#bbb',
}

# the built-in palettes.  A publication file can add more with
# <define-palette>, so each diagram works with its own copy (see
# builtin_palettes).
palettes = {
    'svg': {},
    'okabe-ito': {**_grays, **_okabe_ito},
    'tol': {**_grays, **_tol},
    'ibm': {**_grays, **_ibm},
    'grayscale': {**_grays, **_grayscale},
}

def builtin_palettes():
    # a fresh copy of the built-in palettes, to which a diagram adds the
    # palettes its publication file defines
    return {name: dict(palette) for name, palette in palettes.items()}

def _localname(element):
    # a tag without its namespace; None for comments and the like
    if not isinstance(element.tag, str):
        return None
    return element.tag.split('}')[-1]

def define_palette(element, available):
    # Add the palette defined by a <define-palette> element to the
    # dictionary available of palettes by name:
    #
    #   <define-palette name="mine" extends="okabe-ito">
    #     <color name="highlight" value="#CC79A7"/>
    #   </define-palette>
    #
    # With @extends, the palette starts from a copy of that palette, which
    # must be built in or defined earlier, and its own colors override the
    # base's.  Without @extends, it has only its own colors.
    name = element.get('name')
    if name is None:
        log.error("<define-palette> needs a @name")
        return
    key = name.strip().lower()

    palette = {}
    base = element.get('extends')
    if base is not None:
        base_key = base.strip().lower()
        if base_key in available:
            palette = dict(available[base_key])
        else:
            log.error(f"<define-palette name=\"{name}\"> extends an unknown palette: {base}")

    for child in element:
        if _localname(child) != 'color':
            continue
        color_name = child.get('name')
        value = child.get('value')
        if color_name is None or value is None:
            log.error(f"A <color> in <define-palette name=\"{name}\"> needs a @name and a @value")
            continue
        palette[color_name.strip().lower()] = value.strip()

    available[key] = palette

def get_palette(name, available=None):
    # the palette with the given name from available (by default, the
    # built-in palettes), or the default palette if there is no name or no
    # palette by that name
    if available is None:
        available = palettes
    if name is None:
        return DEFAULT_PALETTE, available[DEFAULT_PALETTE]
    key = name.strip().lower()
    if key not in available:
        log.error(f"Unknown palette: {name}.  Using the default {DEFAULT_PALETTE} palette")
        return DEFAULT_PALETTE, available[DEFAULT_PALETTE]
    return key, available[key]

# properties in a style attribute whose values are colors
_style_color_properties = {'color', 'fill', 'stroke'}

def _map_color(value, palette):
    # the palette's value for a color name, or the value unchanged
    return palette.get(value.strip().lower(), value)

def _map_style(style, palette):
    declarations = []
    for declaration in style.split(';'):
        if ':' in declaration:
            prop, value = declaration.split(':', 1)
            if prop.strip().lower() in _style_color_properties:
                mapped = _map_color(value, palette)
                if mapped != value:
                    declaration = f'{prop}:{mapped}'
        declarations.append(declaration)
    return ';'.join(declarations)

def apply_palette(root, palette):
    # replace the colors in the SVG tree rooted at root using palette
    if len(palette) == 0:
        return
    for element in root.iter():
        # skip comments and processing instructions
        if not isinstance(element.tag, str):
            continue
        for attr in ('stroke', 'fill'):
            value = element.get(attr)
            if value is not None:
                element.set(attr, _map_color(value, palette))
        style = element.get('style')
        if style is not None:
            element.set('style', _map_style(style, palette))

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
# vision deficiencies, plus grays.  An author who chooses
# one of these palettes accepts its limited set of colors.
#
# Names are matched without regard to case, as in SVG.

DEFAULT_PALETTE = 'svg'

# the grays PreFigure already uses (see utilities.colors), so that gray
# means the same thing whatever palette is active
_grays = {
    'gray': '#777',
    'grey': '#777',
    'lightgray': '#ccc',
    'lightgrey': '#ccc',
    'darkgray': '#333',
    'darkgrey': '#333',
}

# Okabe and Ito, "Color Universal Design" (2002)
_okabe_ito = {
    'orange': '#E69F00',
    'skyblue': '#56B4E9',
    'cyan': '#56B4E9',
    'lightblue': '#56B4E9',
    'bluishgreen': '#009E73',
    'green': '#009E73',
    'yellow': '#F0E442',
    'blue': '#0072B2',
    'vermillion': '#D55E00',
    'red': '#D55E00',
    'reddishpurple': '#CC79A7',
    'purple': '#CC79A7',
    'magenta': '#CC79A7',
}

# Paul Tol's "muted" scheme.  It has no orange, so orange keeps its
# SVG meaning.
_tol = {
    'indigo': '#332288',
    'blue': '#332288',
    'green': '#117733',
    'teal': '#44AA99',
    'cyan': '#88CCEE',
    'lightblue': '#88CCEE',
    'sand': '#DDCC77',
    'yellow': '#DDCC77',
    'rose': '#CC6677',
    'red': '#CC6677',
    'purple': '#AA4499',
    'magenta': '#AA4499',
    'wine': '#882255',
}

# IBM Design Library.  It has no green, so green keeps its SVG meaning,
# and red uses the palette's magenta.
_ibm = {
    'ultramarine': '#648FFF',
    'blue': '#648FFF',
    'indigo': '#785EF0',
    'purple': '#785EF0',
    'magenta': '#DC267F',
    'red': '#DC267F',
    'orange': '#FE6100',
    'gold': '#FFB000',
    'yellow': '#FFB000',
}

# Grays for print.  Thin lines stay distinguishable at only about three
# or four gray levels, so the most-used colors get the widest spread, from
# dark to light.  Light fills such as lightgray stay light.  To tell
# curves apart reliably, combine this with different dash patterns.
_grayscale = {
    'blue': '#333',
    'orange': '#555',
    'red': '#777',
    'green': '#aaa',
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

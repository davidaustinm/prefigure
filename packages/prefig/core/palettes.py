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

palettes = {
    'svg': {},
    'okabe-ito': {**_grays, **_okabe_ito},
    'tol': {**_grays, **_tol},
    'ibm': {**_grays, **_ibm},
}

def get_palette(name):
    # the palette with the given name, or the default palette if there
    # is no name or no palette by that name
    if name is None:
        return DEFAULT_PALETTE, palettes[DEFAULT_PALETTE]
    key = name.strip().lower()
    if key not in palettes:
        log.error(f"Unknown palette: {name}.  Using the default {DEFAULT_PALETTE} palette")
        return DEFAULT_PALETTE, palettes[DEFAULT_PALETTE]
    return key, palettes[key]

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

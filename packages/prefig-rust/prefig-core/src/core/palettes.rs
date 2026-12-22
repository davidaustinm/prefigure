//! Port of prefig/core/palettes.py: color palettes.
//!
//! A palette maps color names to color values. The palette named in the
//! `palette` attribute of `<diagram>` is applied to the finished SVG: every
//! `stroke` and `fill`, and every color in a `style` attribute, whose value
//! is one of the palette's names is replaced by the palette's value. Names
//! that aren't in the palette keep their usual SVG meaning, as does
//! everything else (hex values, `currentColor`, `context-stroke`, `none`,
//! `url(#...)`).
//!
//! The default palette, `svg`, changes nothing. Each of the others focuses on
//! a handful of colors that are distinguishable by people with color vision
//! deficiencies, plus grays.
//!
//! The palettes share a common set of color names, so that a diagram using
//! only these names can be drawn with any palette. The hues are named after
//! the Okabe-Ito colors, which the okabe-ito palette maps in full; the other
//! palettes map as many as they can, and a name a palette doesn't map keeps
//! its SVG color. Within each palette but grayscale, different common names
//! give different colors.
//!
//! A palette may also give colors that don't fit the common set their own
//! names. Every name in every palette is an SVG color name, so switching back
//! to svg, or to a palette without that name, still gives a valid color.
//!
//! Names are matched without regard to case, as in SVG.

use crate::xml::{self, El};
use indexmap::IndexMap;
use std::collections::HashMap;

pub const DEFAULT_PALETTE: &str = "svg";

/// The common color names: hues, then neutrals.
pub const COMMON_HUES: &[&str] = &[
    "blue", "red", "green", "orange", "purple", "yellow", "skyblue",
];
pub const COMMON_NEUTRALS: &[&str] = &[
    "black",
    "white",
    "gray",
    "grey",
    "lightgray",
    "lightgrey",
    "darkgray",
    "darkgrey",
];

/// The grays PreFigure already uses (see utilities::get_color), so that gray
/// means the same thing whatever palette is active. Black and white keep
/// their SVG values.
const GRAYS: &[(&str, &str)] = &[
    ("gray", "#777"),
    ("grey", "#777"),
    ("lightgray", "#ccc"),
    ("lightgrey", "#ccc"),
    ("darkgray", "#333"),
    ("darkgrey", "#333"),
];

/// Okabe and Ito, "Color Universal Design" (2002). Its seven colors (plus
/// black) are the common hues.
const OKABE_ITO: &[(&str, &str)] = &[
    ("blue", "#0072B2"),
    ("red", "#D55E00"),   // vermillion
    ("green", "#009E73"), // bluish green
    ("orange", "#E69F00"),
    ("purple", "#CC79A7"), // reddish purple
    ("yellow", "#F0E442"),
    ("skyblue", "#56B4E9"),
];

/// Paul Tol's "muted" scheme. It has no orange, so orange keeps its SVG
/// color. Its teal and wine don't fit the common set, so they have their own
/// names.
const TOL: &[(&str, &str)] = &[
    ("blue", "#332288"), // indigo
    ("red", "#CC6677"),  // rose
    ("green", "#117733"),
    ("purple", "#AA4499"),
    ("yellow", "#DDCC77"),  // sand
    ("skyblue", "#88CCEE"), // cyan
    ("teal", "#44AA99"),
    ("mediumvioletred", "#882255"), // wine
];

/// IBM Design Library. It has five colors, with no green or sky blue, so those
/// keep their SVG colors.
const IBM: &[(&str, &str)] = &[
    ("blue", "#648FFF"), // ultramarine
    ("red", "#DC267F"),  // magenta
    ("orange", "#FE6100"),
    ("purple", "#785EF0"), // indigo
    ("yellow", "#FFB000"), // gold
];

/// Grays for print. Thin lines stay distinguishable at only a few gray levels,
/// so some hues get close or equal grays (red and gray are both #777); the
/// most-used hues get the widest spread. Light fills such as lightgray stay
/// light. Use styles with different dash patterns as well to tell curves
/// apart.
const GRAYSCALE: &[(&str, &str)] = &[
    ("blue", "#333"),
    ("purple", "#444"),
    ("orange", "#555"),
    ("red", "#777"),
    ("skyblue", "#999"),
    ("green", "#aaa"),
    ("yellow", "#bbb"),
];

/// The built-in palettes: name -> colors. Every palette but the default also
/// maps the grays.
const BUILTIN: &[(&str, &[(&str, &str)])] = &[
    ("svg", &[]),
    ("okabe-ito", OKABE_ITO),
    ("tol", TOL),
    ("ibm", IBM),
    ("grayscale", GRAYSCALE),
];

/// A palette: color name (lowercase) -> value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Palette {
    pub name: String,
    entries: HashMap<String, String>,
}

/// Palettes available to a diagram, by lowercase name.
pub type Palettes = IndexMap<String, Palette>;

impl Palette {
    /// Whether this palette changes nothing (the default `svg` palette).
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The palette's value for a color name, if it has one.
    pub fn lookup(&self, name: &str) -> Option<&str> {
        self.entries
            .get(&name.trim().to_lowercase())
            .map(String::as_str)
    }

    /// The palette's value for a color name, or the value unchanged.
    pub fn map_color(&self, value: &str) -> String {
        self.lookup(value).unwrap_or(value).to_string()
    }
}

/// A fresh copy of the built-in palettes, to which a diagram adds the palettes
/// its publication file defines.
pub fn builtin_palettes() -> Palettes {
    BUILTIN
        .iter()
        .map(|(name, colors)| {
            let mut entries = HashMap::new();
            if !colors.is_empty() {
                for (n, v) in GRAYS.iter().chain(colors.iter()) {
                    entries.insert(n.to_string(), v.to_string());
                }
            }
            let palette = Palette {
                name: name.to_string(),
                entries,
            };
            (name.to_string(), palette)
        })
        .collect()
}

/// Add the palette defined by a `<define-palette>` element to `available`:
///
/// ```xml
/// <define-palette name="mine" extends="okabe-ito">
///   <color name="highlight" value="#CC79A7"/>
/// </define-palette>
/// ```
///
/// With `extends`, the palette starts from a copy of that palette, which must
/// be built in or defined earlier, and its own colors override the base's.
/// Without `extends`, it has only its own colors.
pub fn define_palette(element: &El, available: &mut Palettes) {
    let el = element.borrow();
    let Some(name) = el.get("name") else {
        log::error!("<define-palette> needs a @name");
        return;
    };
    let key = name.trim().to_lowercase();

    let mut entries = HashMap::new();
    if let Some(base) = el.get("extends") {
        match available.get(&base.trim().to_lowercase()) {
            Some(palette) => entries = palette.entries.clone(),
            None => {
                log::error!("<define-palette name=\"{name}\"> extends an unknown palette: {base}")
            }
        }
    }

    for child in &el.children {
        let child = child.borrow();
        if child.tag != "color" {
            continue;
        }
        match (child.get("name"), child.get("value")) {
            (Some(color), Some(value)) => {
                entries.insert(color.trim().to_lowercase(), value.trim().to_string());
            }
            _ => log::error!(
                "A <color> in <define-palette name=\"{name}\"> needs a @name and a @value"
            ),
        }
    }

    let palette = Palette {
        name: key.clone(),
        entries,
    };
    available.insert(key, palette);
}

/// The palette with the given name from `available`, or the default palette
/// if there is no name or no palette by that name.
pub fn get_palette(name: Option<&str>, available: &Palettes) -> Palette {
    let default = || available.get(DEFAULT_PALETTE).cloned().unwrap_or_default();
    let Some(name) = name else {
        return default();
    };
    match available.get(&name.trim().to_lowercase()) {
        Some(palette) => palette.clone(),
        None => {
            log::error!("Unknown palette: {name}.  Using the default {DEFAULT_PALETTE} palette");
            default()
        }
    }
}

/// properties in a style attribute whose values are colors
const STYLE_COLOR_PROPERTIES: &[&str] = &["color", "fill", "stroke"];

fn map_style(style: &str, palette: &Palette) -> String {
    style
        .split(';')
        .map(|declaration| {
            if let Some((prop, value)) = declaration.split_once(':') {
                if STYLE_COLOR_PROPERTIES.contains(&prop.trim().to_lowercase().as_str()) {
                    if let Some(mapped) = palette.lookup(value) {
                        return format!("{prop}:{mapped}");
                    }
                }
            }
            declaration.to_string()
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// Replace the colors in the SVG tree rooted at `root` using `palette`.
pub fn apply_palette(root: &El, palette: &Palette) {
    if palette.is_empty() {
        return;
    }
    for element in xml::iter_subtree(root) {
        let mut el = element.borrow_mut();
        for attr in ["stroke", "fill"] {
            if let Some(value) = el.get(attr) {
                el.set(attr, &palette.map_color(&value));
            }
        }
        if let Some(style) = el.get("style") {
            el.set("style", &map_style(&style, palette));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette(name: &str) -> Palette {
        get_palette(Some(name), &builtin_palettes())
    }

    #[test]
    fn default_palette_changes_nothing() {
        let svg = get_palette(None, &builtin_palettes());
        assert!(svg.is_empty());
        assert_eq!(svg.map_color("blue"), "blue");
        assert_eq!(svg.map_color("gray"), "gray");
    }

    #[test]
    fn names_ignore_case_and_unknown_names_fall_back() {
        let p = palette("Okabe-Ito");
        assert_eq!(p.name, "okabe-ito");
        assert_eq!(p.map_color("Red"), "#D55E00");
        assert_eq!(p.map_color("magenta"), "magenta");
        assert_eq!(p.map_color("gray"), "#777");
        assert_eq!(p.map_color("cornflowerblue"), "cornflowerblue");
        assert_eq!(p.map_color("#123456"), "#123456");
        assert_eq!(p.map_color("currentColor"), "currentColor");
        assert_eq!(p.map_color("none"), "none");
        assert_eq!(palette("tol").map_color("orange"), "orange");
        assert_eq!(palette("ibm").map_color("green"), "green");
        assert_eq!(palette("nope").name, "svg");
        // grayscale maps every common hue, though some grays are close
        let gray = palette("grayscale");
        let grays: Vec<String> = COMMON_HUES.iter().map(|h| gray.map_color(h)).collect();
        assert_eq!(
            grays,
            ["#333", "#777", "#aaa", "#555", "#444", "#bbb", "#999"]
        );
        assert_eq!(gray.map_color("lightgray"), "#ccc");
    }

    #[test]
    fn style_colors_are_mapped() {
        let p = palette("okabe-ito");
        assert_eq!(
            map_style("vertical-align: -0.200px; color:purple", &p),
            "vertical-align: -0.200px; color:#CC79A7"
        );
        assert_eq!(
            map_style("background-color:red", &p),
            "background-color:red"
        );
    }

    #[test]
    fn tree_is_recolored() {
        let root = xml::parse_str(
            r##"<svg><g stroke="blue" fill="url(#t)"><path fill="Green" stroke="#000"/></g></svg>"##,
        )
        .unwrap();
        apply_palette(&root, &palette("okabe-ito"));
        let s = xml::to_string(&root);
        assert!(s.contains(r##"stroke="#0072B2""##), "{s}");
        assert!(s.contains(r##"fill="url(#t)""##), "{s}");
        assert!(s.contains(r##"fill="#009E73""##), "{s}");
        assert!(s.contains(r##"stroke="#000""##), "{s}");
    }

    fn define(source: &str, available: &mut Palettes) {
        define_palette(&xml::parse_str(source).unwrap(), available);
    }

    #[test]
    fn define_palette_extends_a_builtin_or_an_earlier_definition() {
        let mut available = builtin_palettes();
        define(
            r##"<define-palette name="Base" extends="okabe-ito">
                  <color name="Highlight" value="#CC79A7"/>
                </define-palette>"##,
            &mut available,
        );
        define(
            r##"<define-palette name="mine" extends="base">
                  <color name="blue" value="#112233"/>
                </define-palette>"##,
            &mut available,
        );
        let p = get_palette(Some("MINE"), &available);
        assert_eq!(p.map_color("blue"), "#112233");
        assert_eq!(p.map_color("highlight"), "#CC79A7");
        assert_eq!(p.map_color("red"), "#D55E00");
        assert_eq!(p.map_color("gray"), "#777");
    }

    #[test]
    fn define_palette_without_a_known_base_has_only_its_colors() {
        let mut available = builtin_palettes();
        define(
            r##"<define-palette name="mine" extends="nope">
                  <color name="highlight" value="#CC79A7"/>
                </define-palette>"##,
            &mut available,
        );
        define(r#"<define-palette name="empty"/>"#, &mut available);
        let p = get_palette(Some("mine"), &available);
        assert_eq!(p.map_color("highlight"), "#CC79A7");
        assert_eq!(p.map_color("blue"), "blue");
        assert_eq!(p.map_color("gray"), "gray");
        assert!(get_palette(Some("empty"), &available).is_empty());
    }

    #[test]
    fn redefining_a_builtin_leaves_the_builtins_unchanged() {
        let mut available = builtin_palettes();
        define(
            r##"<define-palette name="okabe-ito"><color name="blue" value="#000"/></define-palette>"##,
            &mut available,
        );
        assert_eq!(
            get_palette(Some("okabe-ito"), &available).map_color("red"),
            "red"
        );
        assert_eq!(palette("okabe-ito").map_color("blue"), "#0072B2");
    }

    /// The 147 SVG 1.1 color keywords
    const SVG_COLOR_NAMES: &[&str] = &[
        "aliceblue",
        "antiquewhite",
        "aqua",
        "aquamarine",
        "azure",
        "beige",
        "bisque",
        "black",
        "blanchedalmond",
        "blue",
        "blueviolet",
        "brown",
        "burlywood",
        "cadetblue",
        "chartreuse",
        "chocolate",
        "coral",
        "cornflowerblue",
        "cornsilk",
        "crimson",
        "cyan",
        "darkblue",
        "darkcyan",
        "darkgoldenrod",
        "darkgray",
        "darkgreen",
        "darkgrey",
        "darkkhaki",
        "darkmagenta",
        "darkolivegreen",
        "darkorange",
        "darkorchid",
        "darkred",
        "darksalmon",
        "darkseagreen",
        "darkslateblue",
        "darkslategray",
        "darkslategrey",
        "darkturquoise",
        "darkviolet",
        "deeppink",
        "deepskyblue",
        "dimgray",
        "dimgrey",
        "dodgerblue",
        "firebrick",
        "floralwhite",
        "forestgreen",
        "fuchsia",
        "gainsboro",
        "ghostwhite",
        "gold",
        "goldenrod",
        "gray",
        "green",
        "greenyellow",
        "grey",
        "honeydew",
        "hotpink",
        "indianred",
        "indigo",
        "ivory",
        "khaki",
        "lavender",
        "lavenderblush",
        "lawngreen",
        "lemonchiffon",
        "lightblue",
        "lightcoral",
        "lightcyan",
        "lightgoldenrodyellow",
        "lightgray",
        "lightgreen",
        "lightgrey",
        "lightpink",
        "lightsalmon",
        "lightseagreen",
        "lightskyblue",
        "lightslategray",
        "lightslategrey",
        "lightsteelblue",
        "lightyellow",
        "lime",
        "limegreen",
        "linen",
        "magenta",
        "maroon",
        "mediumaquamarine",
        "mediumblue",
        "mediumorchid",
        "mediumpurple",
        "mediumseagreen",
        "mediumslateblue",
        "mediumspringgreen",
        "mediumturquoise",
        "mediumvioletred",
        "midnightblue",
        "mintcream",
        "mistyrose",
        "moccasin",
        "navajowhite",
        "navy",
        "oldlace",
        "olive",
        "olivedrab",
        "orange",
        "orangered",
        "orchid",
        "palegoldenrod",
        "palegreen",
        "paleturquoise",
        "palevioletred",
        "papayawhip",
        "peachpuff",
        "peru",
        "pink",
        "plum",
        "powderblue",
        "purple",
        "red",
        "rosybrown",
        "royalblue",
        "saddlebrown",
        "salmon",
        "sandybrown",
        "seagreen",
        "seashell",
        "sienna",
        "silver",
        "skyblue",
        "slateblue",
        "slategray",
        "slategrey",
        "snow",
        "springgreen",
        "steelblue",
        "tan",
        "teal",
        "thistle",
        "tomato",
        "turquoise",
        "violet",
        "wheat",
        "white",
        "whitesmoke",
        "yellow",
        "yellowgreen",
    ];

    #[test]
    fn common_names_are_svg_colors() {
        for color in COMMON_HUES.iter().chain(COMMON_NEUTRALS) {
            assert!(SVG_COLOR_NAMES.contains(color), "{color}");
        }
    }

    #[test]
    fn okabe_ito_maps_every_common_hue() {
        let okabe_ito = palette("okabe-ito");
        for hue in COMMON_HUES {
            assert!(okabe_ito.lookup(hue).is_some(), "{hue}");
        }
    }

    #[test]
    fn common_hues_stay_distinct() {
        // within a palette, different common hues give different colors, so a
        // diagram keeps its distinctions under any palette (grayscale has too
        // few usable grays for this)
        for (name, palette) in builtin_palettes() {
            if name == "grayscale" {
                continue;
            }
            let mapped: Vec<&str> = COMMON_HUES
                .iter()
                .filter_map(|h| palette.lookup(h))
                .collect();
            let distinct: std::collections::HashSet<&str> = mapped.iter().copied().collect();
            assert_eq!(mapped.len(), distinct.len(), "{name}");
        }
    }

    #[test]
    fn palette_coverage() {
        // the common hues each palette leaves to their SVG colors
        let missing = |name: &str| -> Vec<&str> {
            let palette = palette(name);
            COMMON_HUES
                .iter()
                .copied()
                .filter(|h| palette.lookup(h).is_none())
                .collect()
        };
        assert!(missing("okabe-ito").is_empty());
        assert_eq!(missing("tol"), ["orange"]);
        assert_eq!(missing("ibm"), ["green", "skyblue"]);
        assert!(missing("grayscale").is_empty());
    }

    #[test]
    fn every_palette_name_is_an_svg_color() {
        // switching back to the svg palette must leave valid colors
        assert_eq!(SVG_COLOR_NAMES.len(), 147);
        for (name, palette) in builtin_palettes() {
            for color in palette.entries.keys() {
                assert!(SVG_COLOR_NAMES.contains(&color.as_str()), "{name}: {color}");
            }
        }
    }
}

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
//! deficiencies, plus grays. Names are matched without regard to case, as in
//! SVG.

use crate::xml::{self, El};

pub const DEFAULT_PALETTE: &str = "svg";

/// A named palette: color name (lowercase) -> value.
pub struct Palette {
    pub name: &'static str,
    entries: &'static [(&'static str, &'static str)],
}

/// The grays PreFigure already uses (see utilities::get_color), so that gray
/// means the same thing whatever palette is active.
const GRAYS: &[(&str, &str)] = &[
    ("gray", "#777"),
    ("grey", "#777"),
    ("lightgray", "#ccc"),
    ("lightgrey", "#ccc"),
    ("darkgray", "#333"),
    ("darkgrey", "#333"),
];

/// Okabe and Ito, "Color Universal Design" (2002)
const OKABE_ITO: &[(&str, &str)] = &[
    ("orange", "#E69F00"),
    ("skyblue", "#56B4E9"),
    ("cyan", "#56B4E9"),
    ("lightblue", "#56B4E9"),
    ("bluishgreen", "#009E73"),
    ("green", "#009E73"),
    ("yellow", "#F0E442"),
    ("blue", "#0072B2"),
    ("vermillion", "#D55E00"),
    ("red", "#D55E00"),
    ("reddishpurple", "#CC79A7"),
    ("purple", "#CC79A7"),
    ("magenta", "#CC79A7"),
];

/// Paul Tol's "muted" scheme. It has no orange, so orange keeps its SVG
/// meaning.
const TOL: &[(&str, &str)] = &[
    ("indigo", "#332288"),
    ("blue", "#332288"),
    ("green", "#117733"),
    ("teal", "#44AA99"),
    ("cyan", "#88CCEE"),
    ("lightblue", "#88CCEE"),
    ("sand", "#DDCC77"),
    ("yellow", "#DDCC77"),
    ("rose", "#CC6677"),
    ("red", "#CC6677"),
    ("purple", "#AA4499"),
    ("magenta", "#AA4499"),
    ("wine", "#882255"),
];

/// IBM Design Library. It has no green, so green keeps its SVG meaning, and
/// red uses the palette's magenta.
const IBM: &[(&str, &str)] = &[
    ("ultramarine", "#648FFF"),
    ("blue", "#648FFF"),
    ("indigo", "#785EF0"),
    ("purple", "#785EF0"),
    ("magenta", "#DC267F"),
    ("red", "#DC267F"),
    ("orange", "#FE6100"),
    ("gold", "#FFB000"),
    ("yellow", "#FFB000"),
];

static PALETTES: &[Palette] = &[
    Palette {
        name: "svg",
        entries: &[],
    },
    Palette {
        name: "okabe-ito",
        entries: OKABE_ITO,
    },
    Palette {
        name: "tol",
        entries: TOL,
    },
    Palette {
        name: "ibm",
        entries: IBM,
    },
];

impl Palette {
    /// Whether this palette changes nothing (the default `svg` palette).
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The palette's value for a color name, if it has one. Every palette but
    /// the default also maps the grays.
    pub fn lookup(&self, name: &str) -> Option<&'static str> {
        if self.is_empty() {
            return None;
        }
        let key = name.trim().to_lowercase();
        self.entries
            .iter()
            .chain(GRAYS.iter())
            .find(|(n, _)| *n == key)
            .map(|(_, v)| *v)
    }

    /// The palette's value for a color name, or the value unchanged.
    pub fn map_color(&self, value: &str) -> String {
        self.lookup(value)
            .map(str::to_string)
            .unwrap_or_else(|| value.to_string())
    }
}

/// The palette with the given name, or the default palette if there is no
/// name or no palette by that name.
pub fn get_palette(name: Option<&str>) -> &'static Palette {
    let default = &PALETTES[0];
    let Some(name) = name else {
        return default;
    };
    let key = name.trim().to_lowercase();
    match PALETTES.iter().find(|p| p.name == key) {
        Some(palette) => palette,
        None => {
            log::error!("Unknown palette: {name}.  Using the default {DEFAULT_PALETTE} palette");
            default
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

    #[test]
    fn default_palette_changes_nothing() {
        let svg = get_palette(None);
        assert!(svg.is_empty());
        assert_eq!(svg.map_color("blue"), "blue");
        assert_eq!(svg.map_color("gray"), "gray");
    }

    #[test]
    fn names_ignore_case_and_unknown_names_fall_back() {
        let p = get_palette(Some("Okabe-Ito"));
        assert_eq!(p.name, "okabe-ito");
        assert_eq!(p.map_color("Red"), "#D55E00");
        assert_eq!(p.map_color("vermillion"), "#D55E00");
        assert_eq!(p.map_color("gray"), "#777");
        assert_eq!(p.map_color("cornflowerblue"), "cornflowerblue");
        assert_eq!(p.map_color("#123456"), "#123456");
        assert_eq!(p.map_color("currentColor"), "currentColor");
        assert_eq!(p.map_color("none"), "none");
        assert_eq!(get_palette(Some("tol")).map_color("orange"), "orange");
        assert_eq!(get_palette(Some("ibm")).map_color("green"), "green");
        assert_eq!(get_palette(Some("nope")).name, "svg");
    }

    #[test]
    fn style_colors_are_mapped() {
        let p = get_palette(Some("okabe-ito"));
        assert_eq!(
            map_style("vertical-align: -0.200px; color:magenta", p),
            "vertical-align: -0.200px; color:#CC79A7"
        );
        assert_eq!(map_style("background-color:red", p), "background-color:red");
    }

    #[test]
    fn tree_is_recolored() {
        let root = xml::parse_str(
            r##"<svg><g stroke="blue" fill="url(#t)"><path fill="Green" stroke="#000"/></g></svg>"##,
        )
        .unwrap();
        apply_palette(&root, get_palette(Some("okabe-ito")));
        let s = xml::to_string(&root);
        assert!(s.contains(r##"stroke="#0072B2""##), "{s}");
        assert!(s.contains(r##"fill="url(#t)""##), "{s}");
        assert!(s.contains(r##"fill="#009E73""##), "{s}");
        assert!(s.contains(r##"stroke="#000""##), "{s}");
    }
}

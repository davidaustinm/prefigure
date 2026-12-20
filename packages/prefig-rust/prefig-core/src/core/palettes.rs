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
use indexmap::IndexMap;
use std::collections::HashMap;

pub const DEFAULT_PALETTE: &str = "svg";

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

/// Grays for print. Thin lines stay distinguishable at only about three or
/// four gray levels, so the most-used colors get the widest spread, from dark
/// to light. Light fills such as lightgray stay light. To tell curves apart
/// reliably, combine this with different dash patterns.
const GRAYSCALE: &[(&str, &str)] = &[
    ("blue", "#333"),
    ("orange", "#555"),
    ("red", "#777"),
    ("green", "#aaa"),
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
        assert_eq!(p.map_color("vermillion"), "#D55E00");
        assert_eq!(p.map_color("gray"), "#777");
        assert_eq!(p.map_color("cornflowerblue"), "cornflowerblue");
        assert_eq!(p.map_color("#123456"), "#123456");
        assert_eq!(p.map_color("currentColor"), "currentColor");
        assert_eq!(p.map_color("none"), "none");
        assert_eq!(palette("tol").map_color("orange"), "orange");
        assert_eq!(palette("ibm").map_color("green"), "green");
        assert_eq!(palette("nope").name, "svg");
        let gray = palette("grayscale");
        assert_eq!(gray.map_color("blue"), "#333");
        assert_eq!(gray.map_color("orange"), "#555");
        assert_eq!(gray.map_color("red"), "#777");
        assert_eq!(gray.map_color("green"), "#aaa");
        assert_eq!(gray.map_color("lightgray"), "#ccc");
        assert_eq!(gray.map_color("purple"), "purple");
    }

    #[test]
    fn style_colors_are_mapped() {
        let p = palette("okabe-ito");
        assert_eq!(
            map_style("vertical-align: -0.200px; color:magenta", &p),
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
}

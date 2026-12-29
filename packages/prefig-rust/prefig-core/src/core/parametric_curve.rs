//! Port of prefig/core/parametric_curve.py.

use crate::core::arrow;
use crate::core::diagram::Diagram;
use crate::core::math_utilities::length;
use crate::core::utilities::{self as util, pt2str};
use crate::evaluator::interp_call;
use crate::value::Value;
use crate::xml::{self, El};

const SEPARATION_TOLERANCE: f64 = 5.0;
/// How many times `take_step` halves a step, so a jump in the curve can't make
/// it recurse forever
const MAX_DEPTH: u32 = 20;

/// The curve's point at `t` in SVG coordinates, or `None` where the curve isn't
/// defined, such as where a coordinate is NaN.
fn eval_curve(diagram: &mut Diagram, f: &Value, t: f64) -> Option<[f64; 2]> {
    let v = interp_call(f, &[Value::Num(t)], &mut diagram.ctx)
        .ok()?
        .as_vec_f64()
        .ok()?;
    if v.len() < 2 || v[0].is_nan() || v[1].is_nan() {
        return None;
    }
    Some(diagram.transform([v[0], v[1]]))
}

/// Where the curve stops being defined between the parameters `good`, where it
/// is defined, and `bad`, where it isn't.
fn last_defined(diagram: &mut Diagram, f: &Value, mut good: f64, mut bad: f64) -> f64 {
    for _ in 0..8 {
        let middle = (good + bad) / 2.0;
        if eval_curve(diagram, f, middle).is_none() {
            bad = middle;
        } else {
            good = middle;
        }
    }
    good
}

pub fn parametric_curve(
    element: &El,
    diagram: &mut Diagram,
    parent: &El,
    outline_group: Option<&El>,
) {
    diagram.apply_styles(element);
    let function_attr = element.borrow().get("function").unwrap_or_default();
    let Ok(f) = diagram.ctx.valid_eval(&function_attr) else {
        log::error!("Error in <parametric-curve> defining function={function_attr}");
        return;
    };
    let domain_attr = element.borrow().get("domain").unwrap_or_default();
    let Some(domain) = diagram
        .ctx
        .valid_eval(&domain_attr)
        .ok()
        .and_then(|v| v.as_vec_f64().ok())
    else {
        log::error!("Error in <parametric-curve> defining domain={domain_attr}");
        return;
    };

    let arrows: i64 = element.borrow().get_or("arrows", "0").parse().unwrap_or(0);
    let n: usize = element.borrow().get_or("N", "100").parse().unwrap_or(100);

    let mut t = domain[0];
    let dt = (domain[1] - domain[0]) / n as f64;
    let mut points = Vec::new();
    let p = eval_curve(diagram, &f, t);
    if let Some(p) = p {
        points.push(format!("M {}", pt2str(p, " ")));
    }
    // Where the curve isn't defined, such as where f(t) is NaN, the path has a
    // gap. At each end of a gap, we find where the curve stops being defined,
    // as <graph> does.
    let mut defined = p.is_some();
    for _ in 0..n {
        let t1 = t + dt;
        if eval_curve(diagram, &f, t1).is_none() {
            if defined {
                let edge = last_defined(diagram, &f, t, t1);
                take_step(diagram, &f, t, edge - t, 0, &mut points);
            }
            defined = false;
        } else if !defined {
            let edge = last_defined(diagram, &f, t1, t);
            if let Some(p) = eval_curve(diagram, &f, edge) {
                points.push(format!("M {}", pt2str(p, " ")));
            }
            take_step(diagram, &f, edge, t1 - edge, 0, &mut points);
            defined = true;
        } else {
            take_step(diagram, &f, t, dt, 0, &mut points);
        }
        t += dt;
    }

    if element.borrow().get_or("closed", "no") == "yes" {
        points.push("Z".to_string());
    }

    let arrow_location = element.borrow().get("arrow-location");
    if arrows > 0 {
        if let Some(attr) = arrow_location {
            if let Some(arrow_location) = diagram
                .ctx
                .valid_eval(&attr)
                .ok()
                .and_then(|v| v.as_num().ok())
            {
                let num_pts = 5;
                let mut t = arrow_location - num_pts as f64 * dt;
                if let Some(p) = eval_curve(diagram, &f, t) {
                    points.push(format!("M {}", pt2str(p, " ")));
                }
                for _ in 0..num_pts {
                    t += dt;
                    if let Some(p) = eval_curve(diagram, &f, t) {
                        points.push(format!("L {}", pt2str(p, " ")));
                    }
                }
            }
        }
    }

    let d = points.join(" ");

    if diagram.output_format() == "tactile" {
        element.borrow_mut().set("stroke", "black");
        util::set_tactile_fill(element);
    } else {
        util::set_attr(element, "stroke", "blue", &mut diagram.ctx);
        util::set_attr(element, "fill", "none", &mut diagram.ctx);
    }
    util::set_attr(element, "thickness", "2", &mut diagram.ctx);

    let path = xml::new_element("path");
    let id = element.borrow().get("id");
    diagram.add_id(&path, id.as_deref());
    diagram.register_svg_element(element, &path);

    path.borrow_mut().set("d", &d);
    let attrs = util::get_2d_attr(element, diagram);
    util::add_attr(&path, attrs);

    let clip = element.borrow().get_or("cliptobbox", "yes");
    element.borrow_mut().set("cliptobbox", &clip);
    util::cliptobbox(&path, element, diagram);

    let (mut forward, mut backward) = ("marker-end", "marker-start");
    if element.borrow().get_or("reverse", "no") == "yes" {
        std::mem::swap(&mut forward, &mut backward);
    }
    let arrow_width = element.borrow().get("arrow-width");
    let arrow_angles = element.borrow().get("arrow-angles");
    if arrows > 0 {
        arrow::add_arrowhead_to_path(
            diagram,
            forward,
            &path,
            arrow_width.as_deref(),
            arrow_angles.as_deref(),
        );
    }
    if arrows > 1 {
        arrow::add_arrowhead_to_path(
            diagram,
            backward,
            &path,
            arrow_width.as_deref(),
            arrow_angles.as_deref(),
        );
    }

    if let Some(outline_group) = outline_group {
        diagram.add_outline(element, &path, outline_group, None, None);
        finish_outline(element, diagram, parent);
    } else if element.borrow().get_or("outline", "no") == "yes"
        || diagram.output_format() == "tactile"
    {
        diagram.add_outline(element, &path, parent, None, None);
        finish_outline(element, diagram, parent);
    } else {
        xml::append(parent, &path);
    }
}

/// The path from `t0` to `t0 + dt`, halving the step until consecutive points
/// are close on screen. A point where the curve isn't defined breaks the path.
fn take_step(
    diagram: &mut Diagram,
    f: &Value,
    t0: f64,
    dt: f64,
    depth: u32,
    out: &mut Vec<String>,
) {
    let last_p = eval_curve(diagram, f, t0);
    let t1 = t0 + dt;
    let Some(p) = eval_curve(diagram, f, t1) else {
        return;
    };
    let Some(last_p) = last_p else {
        out.push(format!("M {}", pt2str(p, " ")));
        return;
    };
    if length([p[0] - last_p[0], p[1] - last_p[1]]) < SEPARATION_TOLERANCE || depth >= MAX_DEPTH {
        out.push(format!("L {}", pt2str(p, " ")));
        return;
    }
    let dt = dt / 2.0;
    take_step(diagram, f, t0, dt, depth + 1, out);
    take_step(diagram, f, t0 + dt, dt, depth + 1, out);
}

fn finish_outline(element: &El, diagram: &mut Diagram, parent: &El) {
    let stroke = element.borrow().get("stroke");
    let thickness = element.borrow().get("thickness");
    let fill = element.borrow().get_or("fill", "none");
    diagram.finish_outline(element, stroke, thickness, &fill, parent, None);
}

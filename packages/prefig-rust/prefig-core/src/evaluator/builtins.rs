//! Built-in functions available in author expressions.
//!
//! Mirrors what Python's user_namespace assembles from `math` plus
//! prefig/core/math_utilities.py. Functions that need the diagram (intersect,
//! proj_2d, …) arrive later with the EvalEnv handle (outline §4.1).

use super::interp::call_value;
use super::{EvalError, ExpressionContext};
use crate::core::calculus;
use crate::value::Value;

fn err(m: impl Into<String>) -> EvalError {
    EvalError::new(m)
}

fn arity(name: &str, args: &[Value], n: usize) -> Result<(), EvalError> {
    if args.len() != n {
        return Err(err(format!(
            "{name}() takes {n} arguments, got {}",
            args.len()
        )));
    }
    Ok(())
}

fn num(name: &str, args: &[Value], i: usize) -> Result<f64, EvalError> {
    args.get(i)
        .ok_or_else(|| err(format!("{name}(): missing argument {i}")))?
        .as_num()
}

fn one_num(name: &str, args: &[Value], f: impl Fn(f64) -> f64) -> Result<Value, EvalError> {
    arity(name, args, 1)?;
    Ok(Value::Num(f(num(name, args, 0)?)))
}

fn two_num(name: &str, args: &[Value], f: impl Fn(f64, f64) -> f64) -> Result<Value, EvalError> {
    arity(name, args, 2)?;
    Ok(Value::Num(f(num(name, args, 0)?, num(name, args, 1)?)))
}

const NAMES: &[&str] = &[
    // from math
    "sin",
    "cos",
    "tan",
    "asin",
    "acos",
    "atan",
    "atan2",
    "sinh",
    "cosh",
    "tanh",
    "asinh",
    "acosh",
    "atanh",
    "exp",
    "log",
    "log2",
    "log10",
    "sqrt",
    "floor",
    "ceil",
    "degrees",
    "radians",
    "factorial",
    "comb",
    "fabs",
    "hypot",
    "copysign",
    "trunc",
    "isclose",
    "gcd",
    "pow",
    // python builtins whitelisted in user_namespace
    "max",
    "min",
    "round",
    "abs",
    // math_utilities
    "ln",
    "sec",
    "csc",
    "cot",
    "dot",
    "distance",
    "length",
    "normalize",
    "midpoint",
    "angle",
    "roll",
    "choose",
    "append",
    "chi_oo",
    "chi_oc",
    "chi_co",
    "chi_cc",
    "rotate",
    "deriv",
    "grad",
    "zip_lists",
    "evaluate_bezier",
    "eulers_method",
    "filter",
    "proj_2d",
    "line_intersection",
    "line_line",
    "intersect",
    "solve",
    "delta",
    // math_utilities: plane geometry
    "perp_bisector",
    "perp_through",
    "parallel_through",
    "median",
    "foot",
    "altitude",
    "angle_bisector",
    "ex_angle_bisector",
    "angle_n_sect",
    "centroid",
    "circumcenter",
    "orthocenter",
    "incenter",
    "excenter",
    "inradius",
    "circumradius",
    "exradius",
    "circumcircle",
    "incircle",
    "excircle",
    "line_circle",
    "circle_circle",
];

pub fn is_builtin(name: &str) -> bool {
    NAMES.contains(&name)
}

pub fn call(name: &str, args: &[Value], ctx: &mut ExpressionContext) -> Result<Value, EvalError> {
    match name {
        "sin" => one_num(name, args, f64::sin),
        "cos" => one_num(name, args, f64::cos),
        "tan" => one_num(name, args, f64::tan),
        // Python's math module raises on domain errors (unlike IEEE NaN);
        // graphing code relies on these being errors to find domain edges
        "asin" | "acos" => {
            arity(name, args, 1)?;
            let x = num(name, args, 0)?;
            if !(-1.0..=1.0).contains(&x) {
                return Err(err(format!("math domain error: {name}({x})")));
            }
            Ok(Value::Num(if name == "asin" { x.asin() } else { x.acos() }))
        }
        "atan" => one_num(name, args, f64::atan),
        "atan2" => two_num(name, args, f64::atan2),
        "sinh" => one_num(name, args, f64::sinh),
        "cosh" => one_num(name, args, f64::cosh),
        "tanh" => one_num(name, args, f64::tanh),
        "asinh" => one_num(name, args, f64::asinh),
        "acosh" => one_num(name, args, f64::acosh),
        "atanh" => one_num(name, args, f64::atanh),
        "exp" => one_num(name, args, f64::exp),
        "ln" => {
            arity(name, args, 1)?;
            checked_log(num(name, args, 0)?, f64::ln)
        }
        "log" => match args.len() {
            1 => checked_log(num(name, args, 0)?, f64::ln),
            2 => {
                let base = num(name, args, 1)?;
                checked_log(num(name, args, 0)?, move |x| x.log(base))
            }
            n => Err(err(format!("log() takes 1 or 2 arguments, got {n}"))),
        },
        "log2" => {
            arity(name, args, 1)?;
            checked_log(num(name, args, 0)?, f64::log2)
        }
        "log10" => {
            arity(name, args, 1)?;
            checked_log(num(name, args, 0)?, f64::log10)
        }
        "sqrt" => {
            arity(name, args, 1)?;
            let x = num(name, args, 0)?;
            if x < 0.0 {
                return Err(err(format!("math domain error: sqrt({x})")));
            }
            Ok(Value::Num(x.sqrt()))
        }
        "floor" => one_num(name, args, f64::floor),
        "ceil" => one_num(name, args, f64::ceil),
        "degrees" => one_num(name, args, f64::to_degrees),
        "radians" => one_num(name, args, f64::to_radians),
        "fabs" => one_num(name, args, f64::abs),
        "trunc" => one_num(name, args, f64::trunc),
        "hypot" => two_num(name, args, f64::hypot),
        "copysign" => two_num(name, args, f64::copysign),
        // agrees with a^b
        "pow" => two_num(name, args, crate::value::real_pow),
        "factorial" => one_num(name, args, |n| (2..=(n as u64)).product::<u64>() as f64),
        "comb" | "choose" => {
            arity(name, args, 2)?;
            let (n, k) = (num(name, args, 0)? as u64, num(name, args, 1)? as u64);
            Ok(Value::Num(binomial(n, k)))
        }
        "gcd" => two_num(name, args, |a, b| {
            let (mut a, mut b) = ((a as i64).unsigned_abs(), (b as i64).unsigned_abs());
            while b != 0 {
                (a, b) = (b, a % b);
            }
            a as f64
        }),
        "isclose" => {
            arity(name, args, 2)?;
            let (a, b) = (num(name, args, 0)?, num(name, args, 1)?);
            // math.isclose defaults: rel_tol=1e-9, abs_tol=0
            Ok(Value::Bool((a - b).abs() <= 1e-9 * a.abs().max(b.abs())))
        }
        "sec" => one_num(name, args, |x| 1.0 / x.cos()),
        "csc" => one_num(name, args, |x| 1.0 / x.sin()),
        "cot" => one_num(name, args, |x| 1.0 / x.tan()),

        "abs" => {
            arity(name, args, 1)?;
            abs_value(&args[0])
        }
        "max" | "min" => {
            if args.is_empty() {
                return Err(err(format!("{name}() needs at least one argument")));
            }
            // max((1,2,3)) over a single vector, or max(1, 2, 3) over scalars
            let nums: Vec<f64> = if args.len() == 1 {
                args[0].as_vec_f64()?
            } else {
                args.iter().map(|v| v.as_num()).collect::<Result<_, _>>()?
            };
            let init = nums[0];
            let folded = nums.into_iter().fold(init, |acc, x| {
                if name == "max" {
                    acc.max(x)
                } else {
                    acc.min(x)
                }
            });
            Ok(Value::Num(folded))
        }
        "round" => match args.len() {
            // Python round() is banker's rounding
            1 => one_num(name, args, f64::round_ties_even),
            2 => two_num(name, args, |x, nd| {
                if nd >= 0.0 {
                    // Python rounds the true decimal value (half-to-even); Rust's
                    // float formatter does exactly that, while multiply-by-10^n
                    // would introduce binary error (round(2.675, 2) must be 2.67)
                    format!("{x:.*}", nd as usize).parse().unwrap_or(x)
                } else {
                    let scale = 10f64.powi(nd as i32);
                    (x * scale).round_ties_even() / scale
                }
            }),
            n => Err(err(format!("round() takes 1 or 2 arguments, got {n}"))),
        },

        "dot" => {
            arity(name, args, 2)?;
            let (u, v) = (args[0].as_vec_f64()?, args[1].as_vec_f64()?);
            if u.len() != v.len() {
                return Err(err("dot(): vectors have different lengths"));
            }
            Ok(Value::Num(u.iter().zip(&v).map(|(a, b)| a * b).sum()))
        }
        "length" => {
            arity(name, args, 1)?;
            Ok(Value::Num(norm(&args[0].as_vec_f64()?)))
        }
        // distance(p, q) between two points, or distance(p, L) from the
        // point p to the line L, given by two points on it
        "distance" => {
            arity(name, args, 2)?;
            let p = args[0].as_vec_f64()?;
            let diff_to = |q: &[f64]| -> Result<Vec<f64>, EvalError> {
                if p.len() != q.len() {
                    return Err(err("distance(): points have different dimensions"));
                }
                Ok(p.iter().zip(q).map(|(a, b)| a - b).collect())
            };
            if args[1].rank() == 2 {
                let line = items(name, &args[1], 2, "a point or a line given by two points")?;
                let (a, b) = (line[0].as_vec_f64()?, line[1].as_vec_f64()?);
                let v: Vec<f64> = b.iter().zip(&a).map(|(x, y)| x - y).collect();
                let vv: f64 = v.iter().map(|x| x * x).sum();
                let pa = diff_to(&a)?;
                if vv == 0.0 {
                    // the two points of L coincide
                    return Ok(Value::Num(norm(&pa)));
                }
                // f = a + dot(p - a, v) / vv * v, then |p - f|
                let t = pa.iter().zip(&v).map(|(x, y)| x * y).sum::<f64>() / vv;
                let f: Vec<f64> = a.iter().zip(&v).map(|(x, y)| x + t * y).collect();
                return Ok(Value::Num(norm(&diff_to(&f)?)));
            }
            Ok(Value::Num(norm(&diff_to(&args[1].as_vec_f64()?)?)))
        }
        "normalize" => {
            arity(name, args, 1)?;
            let u = args[0].as_vec_f64()?;
            let n = norm(&u);
            if n == 0.0 {
                return Err(err("normalize(): zero vector"));
            }
            Ok(nums_to_value(u.iter().map(|x| x / n)))
        }
        "midpoint" => {
            arity(name, args, 2)?;
            let (u, v) = (args[0].as_vec_f64()?, args[1].as_vec_f64()?);
            Ok(nums_to_value(u.iter().zip(&v).map(|(a, b)| 0.5 * (a + b))))
        }
        "angle" => {
            let p = args
                .first()
                .ok_or_else(|| err("angle() needs a point"))?
                .as_vec_f64()?;
            let radians = p[1].atan2(p[0]);
            let degrees_wanted = match args.get(1) {
                None => true,
                Some(Value::Str(s)) => s == "deg",
                Some(other) => return Err(err(format!("angle(): bad units {other:?}"))),
            };
            Ok(Value::Num(if degrees_wanted {
                radians.to_degrees()
            } else {
                radians
            }))
        }
        "rotate" => {
            arity(name, args, 2)?;
            let v = args[0].as_vec_f64()?;
            let theta = num(name, args, 1)?;
            let (c, s) = (theta.cos(), theta.sin());
            Ok(nums_to_value(
                [c * v[0] - s * v[1], s * v[0] + c * v[1]].into_iter(),
            ))
        }
        "roll" => {
            arity(name, args, 1)?;
            match &args[0] {
                Value::Array(items) if !items.is_empty() => {
                    let mut rolled = items.clone();
                    rolled.rotate_right(1);
                    Ok(Value::Array(rolled))
                }
                other => Err(err(format!("roll(): expected an array, found {other:?}"))),
            }
        }
        "append" => {
            arity(name, args, 2)?;
            match &args[0] {
                Value::Array(items) => {
                    let mut out = items.clone();
                    out.push(args[1].clone());
                    Ok(Value::Array(out))
                }
                other => Err(err(format!("append(): expected an array, found {other:?}"))),
            }
        }
        "zip_lists" => {
            arity(name, args, 2)?;
            match (&args[0], &args[1]) {
                (Value::Array(a), Value::Array(b)) => Ok(Value::Array(
                    a.iter()
                        .zip(b)
                        .map(|(x, y)| Value::Array(vec![x.clone(), y.clone()]))
                        .collect(),
                )),
                _ => Err(err("zip_lists(): expected two arrays")),
            }
        }
        "chi_oo" | "chi_oc" | "chi_co" | "chi_cc" => {
            arity(name, args, 3)?;
            let (a, b, t) = (
                num(name, args, 0)?,
                num(name, args, 1)?,
                num(name, args, 2)?,
            );
            let lower = if name.as_bytes()[4] == b'o' {
                t > a
            } else {
                t >= a
            };
            let upper = if name.as_bytes()[5] == b'o' {
                t < b
            } else {
                t <= b
            };
            Ok(Value::Num(if lower && upper { 1.0 } else { 0.0 }))
        }
        "evaluate_bezier" => {
            arity(name, args, 2)?;
            evaluate_bezier(&args[0], num(name, args, 1)?)
        }
        "deriv" => {
            arity(name, args, 2)?;
            let f = args[0].clone();
            let a = num(name, args, 1)?;
            value_derivative(&f, a, ctx)
        }
        "grad" => {
            arity(name, args, 2)?;
            let f = args[0].clone();
            let a = args[1].as_vec_f64()?;
            let mut grad = Vec::with_capacity(a.len());
            for j in 0..a.len() {
                let mut b: Vec<Value> = a.iter().map(|&x| Value::Num(x)).collect();
                let d = calculus::derivative(
                    |x| {
                        b[j] = Value::Num(x);
                        call_value(&f, &b, ctx)?.as_num()
                    },
                    a[j],
                    true,
                )?;
                grad.push(Value::Num(d));
            }
            Ok(Value::Array(grad))
        }
        "eulers_method" => {
            arity(name, args, 5)?;
            eulers_method(
                &args[0],
                num(name, args, 1)?,
                args[2].clone(),
                num(name, args, 3)?,
                num(name, args, 4)? as usize,
                ctx,
            )
        }
        // delta(t, a): Dirac delta for ODE forcing. In break-collection mode it
        // records the location a; when measuring a jump it fires at t≈a.
        "delta" => {
            arity(name, args, 2)?;
            let t = num(name, args, 0)?;
            let a = num(name, args, 1)?;
            if let Some(breaks) = ctx.delta_breaks.as_mut() {
                breaks.push(a);
                return Ok(Value::Num(0.0));
            }
            // np.isclose defaults: atol=1e-8, rtol=1e-5
            if ctx.delta_on && (t - a).abs() <= 1e-8 + 1e-5 * a.abs() {
                return Ok(Value::Num(1.0));
            }
            Ok(Value::Num(0.0))
        }
        // proj_2d(point): project a 3-D point to the screen via the current
        // 3-D transform (math_utilities.proj_2d).
        "proj_2d" => {
            let p = match args {
                [single] => {
                    let v = single.as_vec_f64()?;
                    if v.len() == 3 {
                        [v[0], v[1], v[2], 1.0]
                    } else if v.len() == 4 {
                        [v[0], v[1], v[2], v[3]]
                    } else {
                        return Err(err("proj_2d(): point must be 3- or 4-dimensional"));
                    }
                }
                [a, b, c] => [a.as_num()?, b.as_num()?, c.as_num()?, 1.0],
                [a, b, c, d] => [a.as_num()?, b.as_num()?, c.as_num()?, d.as_num()?],
                _ => return Err(err("proj_2d(): point must be 3- or 4-dimensional")),
            };
            let (ctm_3d, eye) = ctx
                .env_ctm3d
                .ok_or_else(|| err("proj_2d(): no diagram in context"))?;
            // permute to [x,y,z,1] and project (CTM::project_to_screen)
            let pp = [p[1], p[2], p[0], p[3]];
            let mut out = [0.0f64; 4];
            for (i, row) in ctm_3d.iter().enumerate() {
                out[i] = (0..4).map(|k| row[k] * pp[k]).sum();
            }
            Ok(Value::Array(vec![
                Value::Num(out[0] - eye[0] * out[2]),
                Value::Num(out[1] - eye[1] * out[2]),
            ]))
        }
        // line_intersection([[p1,p2],[q1,q2]]): where two lines meet.
        "line_intersection" => {
            arity(name, args, 1)?;
            line_intersection(&args[0], ctx)
        }
        // line_line is another name for it, matching line_circle and
        // circle_circle; it also takes the lines separately: line_line(L1, L2)
        "line_line" => match args {
            [lines] => line_intersection(lines, ctx),
            [l1, l2] => line_intersection(&Value::Array(vec![l1.clone(), l2.clone()]), ctx),
            _ => Err(err(format!(
                "line_line() takes 1 or 2 arguments, got {}",
                args.len()
            ))),
        },
        // intersect(f, seed[, interval]): a zero of f (or intersection of two
        // graphs / two lines) near seed. solve(f, y, seed) = intersect(f-y).
        "intersect" => intersect(args, ctx),
        "solve" => {
            arity(name, args, 3)?;
            let f = args[0].clone();
            let y = num(name, args, 1)?;
            let seed = num(name, args, 2)?;
            // intersect(lambda x: f(x) - y, seed)
            intersect_fn(
                &mut |x, ctx| Ok(call_value(&f, &[Value::Num(x)], ctx)?.as_num()? - y),
                seed,
                None,
                ctx,
            )
        }
        // math_utilities.filter(df, a, b, value): boolean-mask a CSV column.
        // mask = df[b] == value; return df[a][mask].
        "filter" => {
            arity(name, args, 4)?;
            let Value::Dict(df) = &args[0] else {
                return Err(err("filter(): first argument must be a data table"));
            };
            let col_a = args[1].as_dict_key()?;
            let col_b = args[2].as_dict_key()?;
            let value = &args[3];
            let Some(Value::Array(mask_col)) = df.get(&col_b) else {
                return Err(err(format!("filter(): no column {col_b:?}")));
            };
            let Some(Value::Array(data_col)) = df.get(&col_a) else {
                return Err(err(format!("filter(): no column {col_a:?}")));
            };
            let selected: Vec<Value> = data_col
                .iter()
                .zip(mask_col)
                .filter(|(_, m)| values_equal(m, value))
                .map(|(d, _)| d.clone())
                .collect();
            Ok(Value::Array(selected))
        }
        // Plane geometry (math_utilities.py). A line is two points on it, a
        // circle is (center, radius), and a triangle T = (p, q, r) is worked
        // on at its first vertex p.
        // perp_bisector(p, q) or perp_bisector(L) with L = (p, q)
        "perp_bisector" => {
            let [p, q] = match args {
                [segment] => line2(name, segment)?,
                [p, q] => [pt(name, p)?, pt(name, q)?],
                _ => {
                    return Err(err(format!(
                        "perp_bisector() takes 1 or 2 arguments, got {}",
                        args.len()
                    )))
                }
            };
            Ok(line_value(perp_bisector(p, q)))
        }
        // perp_through and parallel_through take p and the line qr as
        // f(p, (q, r)), f(p, q, r), or f(T) for a triangle T = (p, q, r)
        "perp_through" => Ok(line_value(perp_through(point_and_line(name, args)?))),
        // line through p parallel to qr: the same length and direction as
        // the segment qr, with p its midpoint
        "parallel_through" => {
            let [p, q, r] = point_and_line(name, args)?;
            let half = scale(0.5, sub(r, q));
            Ok(line_value([sub(p, half), add(p, half)]))
        }
        "median" => {
            let [p, q, r] = triangle_args(name, args)?;
            Ok(line_value([p, midpoint2(q, r)]))
        }
        "foot" => Ok(pt_value(foot(triangle_args(name, args)?))),
        "altitude" => {
            let t = triangle_args(name, args)?;
            Ok(line_value([t[0], foot(t)]))
        }
        "angle_bisector" => Ok(line_value(angle_bisector(triangle_args(name, args)?))),
        "ex_angle_bisector" => Ok(line_value(ex_angle_bisector(triangle_args(name, args)?))),
        // angle_n_sect(T, n) or angle_n_sect(p, q, r, n)
        "angle_n_sect" => {
            let (t, n) = match args {
                [t, n] => (triangle(name, t)?, n.as_num()?),
                [p, q, r, n] => ([pt(name, p)?, pt(name, q)?, pt(name, r)?], n.as_num()?),
                _ => {
                    return Err(err(format!(
                        "{name}() takes 2 or 4 arguments, got {}",
                        args.len()
                    )))
                }
            };
            if n != n.trunc() || n < 1.0 {
                return Err(err(format!("{name}() needs a positive integer n, got {n}")));
            }
            Ok(Value::Array(
                angle_n_sect(t, n as usize)
                    .into_iter()
                    .map(line_value)
                    .collect(),
            ))
        }
        "centroid" => {
            let [p, q, r] = triangle_args(name, args)?;
            // (p + q + r) / 3
            let s = add(add(p, q), r);
            Ok(pt_value([s[0] / 3.0, s[1] / 3.0]))
        }
        "circumcenter" | "orthocenter" | "incenter" | "excenter" => Ok(pt_value(triangle_center(
            name,
            triangle_args(name, args)?,
            ctx,
        ))),
        // distance from the incenter to the side pq, so a circle with this
        // center and radius touches the sides
        "inradius" => {
            let [p, q, r] = triangle_args(name, args)?;
            let c = triangle_center("incenter", [p, q, r], ctx);
            Ok(Value::Num(norm(&sub(c, foot([c, p, q])))))
        }
        // radius of the excircle opposite p: the distance from the excenter
        // to the side qr, which the excircle touches
        "exradius" => {
            let [p, q, r] = triangle_args(name, args)?;
            let c = triangle_center("excenter", [p, q, r], ctx);
            Ok(Value::Num(norm(&sub(c, foot([c, q, r])))))
        }
        // a circle (center, radius), finding the center once and measuring
        // the radius as circumradius, inradius and exradius do
        "circumcircle" | "incircle" | "excircle" => {
            let [p, q, r] = triangle_args(name, args)?;
            let (c, radius) = match name {
                "circumcircle" => {
                    let c = triangle_center("circumcenter", [p, q, r], ctx);
                    (c, norm(&sub(c, p)))
                }
                "incircle" => {
                    let c = triangle_center("incenter", [p, q, r], ctx);
                    (c, norm(&sub(c, foot([c, p, q]))))
                }
                // the excircle opposite p, which touches the side qr
                _ => {
                    let c = triangle_center("excenter", [p, q, r], ctx);
                    (c, norm(&sub(c, foot([c, q, r]))))
                }
            };
            Ok(Value::Array(vec![pt_value(c), Value::Num(radius)]))
        }
        // distance from the circumcenter to the vertex p
        "circumradius" => {
            let [p, q, r] = triangle_args(name, args)?;
            let c = triangle_center("circumcenter", [p, q, r], ctx);
            Ok(Value::Num(norm(&sub(c, p))))
        }
        "line_circle" => {
            arity(name, args, 2)?;
            let line = line2(name, &args[0])?;
            let c = circle(name, &args[1])?;
            Ok(points_value(line_circle(line, c)))
        }
        "circle_circle" => {
            arity(name, args, 2)?;
            let c1 = circle(name, &args[0])?;
            let c2 = circle(name, &args[1])?;
            Ok(points_value(circle_circle(c1, c2)))
        }
        _ => Err(err(format!("Unknown function in evaluation: {name}"))),
    }
}

/// math_utilities.line_intersection: intersection of segments p1p2 and q1q2,
/// falling back to the bbox center when the lines are parallel.
fn line_intersection(lines: &Value, ctx: &mut ExpressionContext) -> Result<Value, EvalError> {
    let Value::Array(pair) = lines else {
        return Err(err("line_intersection(): expected two lines"));
    };
    let (Value::Array(l0), Value::Array(l1)) = (&pair[0], &pair[1]) else {
        return Err(err("line_intersection(): expected two lines"));
    };
    let p1 = l0[0].as_vec_f64()?;
    let p2 = l0[1].as_vec_f64()?;
    let q1 = l1[0].as_vec_f64()?;
    let q2 = l1[1].as_vec_f64()?;
    let meet = intersect_lines(
        [[p1[0], p1[1]], [p2[0], p2[1]]],
        [[q1[0], q1[1]], [q2[0], q2[1]]],
        ctx,
    );
    Ok(pt_value(meet))
}

// ---- plane geometry (math_utilities.py) ----
// Each function repeats the arithmetic of its Python counterpart operation
// for operation, so the two versions agree to the last bit or close to it.

type P2 = [f64; 2];

fn add(a: P2, b: P2) -> P2 {
    [a[0] + b[0], a[1] + b[1]]
}

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}

fn scale(s: f64, a: P2) -> P2 {
    [s * a[0], s * a[1]]
}

fn dot2(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// a rotated by 90 degrees
fn perp(a: P2) -> P2 {
    [-a[1], a[0]]
}

/// math_utilities.normalize: 1/length(u) * u
fn unit(a: P2) -> P2 {
    scale(1.0 / norm(&a), a)
}

/// math_utilities.midpoint: 0.5*(u + v)
fn midpoint2(a: P2, b: P2) -> P2 {
    scale(0.5, add(a, b))
}

fn pt(name: &str, v: &Value) -> Result<P2, EvalError> {
    match v.as_vec_f64()?.as_slice() {
        [x, y] => Ok([*x, *y]),
        _ => Err(err(format!("{name}(): expected a 2D point, found {v:?}"))),
    }
}

fn items<'a>(name: &str, v: &'a Value, n: usize, what: &str) -> Result<&'a [Value], EvalError> {
    match v {
        Value::Array(xs) if xs.len() == n => Ok(xs.as_slice()),
        _ => Err(err(format!("{name}(): expected {what}, found {v:?}"))),
    }
}

/// a triangle (p, q, r)
fn triangle(name: &str, v: &Value) -> Result<[P2; 3], EvalError> {
    let xs = items(name, v, 3, "a triangle of three points")?;
    Ok([pt(name, &xs[0])?, pt(name, &xs[1])?, pt(name, &xs[2])?])
}

/// a triangle given as one argument T = (p, q, r) or as three points p, q, r
fn triangle_args(name: &str, args: &[Value]) -> Result<[P2; 3], EvalError> {
    match args {
        [t] => triangle(name, t),
        [p, q, r] => Ok([pt(name, p)?, pt(name, q)?, pt(name, r)?]),
        _ => Err(err(format!(
            "{name}() takes 1 or 3 arguments, got {}",
            args.len()
        ))),
    }
}

/// a point p and a line qr, given as (p, (q, r)), (p, q, r), or a
/// triangle (p, q, r)
fn point_and_line(name: &str, args: &[Value]) -> Result<[P2; 3], EvalError> {
    match args {
        [t] => triangle(name, t),
        [p, line] => {
            let [q, r] = line2(name, line)?;
            Ok([pt(name, p)?, q, r])
        }
        [p, q, r] => Ok([pt(name, p)?, pt(name, q)?, pt(name, r)?]),
        _ => Err(err(format!(
            "{name}() takes 1 to 3 arguments, got {}",
            args.len()
        ))),
    }
}

/// a line given by two points on it
fn line2(name: &str, v: &Value) -> Result<[P2; 2], EvalError> {
    let xs = items(name, v, 2, "a line given by two points")?;
    Ok([pt(name, &xs[0])?, pt(name, &xs[1])?])
}

/// a circle (center, radius)
fn circle(name: &str, v: &Value) -> Result<(P2, f64), EvalError> {
    let xs = items(name, v, 2, "a circle (center, radius)")?;
    Ok((pt(name, &xs[0])?, xs[1].as_num()?))
}

fn pt_value(p: P2) -> Value {
    Value::Array(vec![Value::Num(p[0]), Value::Num(p[1])])
}

fn line_value(l: [P2; 2]) -> Value {
    Value::Array(vec![pt_value(l[0]), pt_value(l[1])])
}

fn points_value(points: Vec<P2>) -> Value {
    Value::Array(points.into_iter().map(pt_value).collect())
}

/// Where two lines meet; the bbox center when they are parallel, as in
/// math_utilities.line_intersection.
fn intersect_lines(l0: [P2; 2], l1: [P2; 2], ctx: &ExpressionContext) -> P2 {
    let [p1, p2] = l0;
    let [q1, q2] = l1;
    let normal = perp(sub(p2, p1));
    let v = sub(q2, q1);
    let denom = dot2(normal, v);
    if denom.abs() < 1e-10 {
        let bbox = ctx.env_bbox.unwrap_or([0.0, 0.0, 0.0, 0.0]);
        return [(bbox[0] + bbox[2]) / 2.0, (bbox[1] + bbox[3]) / 2.0];
    }
    let t = dot2(normal, sub(q1, p1)) / denom;
    sub(q1, scale(t, v))
}

/// circumcenter, orthocenter, incenter or excenter (opposite p) of a triangle
fn triangle_center(which: &str, [p, q, r]: [P2; 3], ctx: &ExpressionContext) -> P2 {
    let (l1, l2) = match which {
        "circumcenter" => (perp_bisector(p, q), perp_bisector(q, r)),
        "orthocenter" => (perp_through([p, q, r]), perp_through([q, r, p])),
        "incenter" => (angle_bisector([p, q, r]), angle_bisector([q, r, p])),
        // the excircle opposite p, tangent to the side qr
        _ => (angle_bisector([p, q, r]), ex_angle_bisector([q, r, p])),
    };
    intersect_lines(l1, l2, ctx)
}

/// perpendicular bisector of the segment pq: from one unit on one side of pq
/// to one unit on the other, centered on the midpoint
fn perp_bisector(p: P2, q: P2) -> [P2; 2] {
    let m = midpoint2(p, q);
    let n = unit(perp(sub(q, p)));
    [sub(m, n), add(m, n)]
}

/// line through p perpendicular to the line qr, from p to its foot on qr
/// (extended if needed); for a triangle this is the altitude from p
fn perp_through([p, q, r]: [P2; 3]) -> [P2; 2] {
    let f = foot([p, q, r]);
    if norm(&sub(p, f)) < 1e-10 {
        // p is on the line qr: go one unit to one side instead
        return [p, add(p, unit(perp(sub(r, q))))];
    }
    [p, f]
}

/// foot of the perpendicular from p to the line qr
fn foot([p, q, r]: [P2; 3]) -> P2 {
    let v = sub(r, q);
    add(q, scale(dot2(sub(p, q), v) / dot2(v, v), v))
}

/// bisector of the angle at p: the segment from p to the side qr, which it
/// divides in the ratio |pq| : |pr|
fn angle_bisector([p, q, r]: [P2; 3]) -> [P2; 2] {
    let a = norm(&sub(p, q));
    let b = norm(&sub(p, r));
    [p, add(q, scale(a / (a + b), sub(r, q)))]
}

/// external bisector of the angle at p, perpendicular to angle_bisector
fn ex_angle_bisector([p, q, r]: [P2; 3]) -> [P2; 2] {
    let u = unit(sub(q, p));
    let mut d = sub(u, unit(sub(r, p)));
    if norm(&d) < 1e-10 {
        // q and r are on the same ray from p
        d = perp(u);
    }
    [p, add(p, unit(d))]
}

/// the n-1 lines from p that divide the angle at p into n equal angles,
/// each from p to where it meets the side qr, in order from pq to pr
fn angle_n_sect([p, q, r]: [P2; 3], n: usize) -> Vec<[P2; 2]> {
    let u = sub(q, p);
    let w = sub(r, p);
    let v = sub(r, q);
    let cross = |a: P2, b: P2| a[0] * b[1] - a[1] * b[0];
    // signed angle from pq to pr
    let theta = cross(u, w).atan2(dot2(u, w));
    (1..n)
        .map(|k| {
            let (sin, cos) = (k as f64 * theta / n as f64).sin_cos();
            let d = [cos * u[0] - sin * u[1], sin * u[0] + cos * u[1]];
            // where the ray p + t*d meets the line q + s*v
            let s = cross(sub(p, q), d) / cross(v, d);
            [p, add(q, scale(s, v))]
        })
        .collect()
}

/// Points where a line meets a circle, in order along the line from its
/// first point; empty if they don't meet, the touching point twice if tangent.
fn line_circle([p1, p2]: [P2; 2], (center, radius): (P2, f64)) -> Vec<P2> {
    let v = sub(p2, p1);
    let w = sub(p1, center);
    let a = dot2(v, v);
    let b = 2.0 * dot2(v, w);
    let c = dot2(w, w) - radius * radius;
    let mut disc = b * b - 4.0 * a * c;
    if disc.abs() <= 1e-10 * (b * b).max((4.0 * a * c).abs()).max(1e-300) {
        disc = 0.0; // tangent, up to rounding either way
    } else if disc < 0.0 {
        log::warn!("line_circle: the line and circle do not intersect");
        return Vec::new();
    }
    let s = disc.sqrt();
    let t1 = (-b - s) / (2.0 * a);
    let t2 = (-b + s) / (2.0 * a);
    vec![add(p1, scale(t1, v)), add(p1, scale(t2, v))]
}

/// Points where two circles meet; empty if they don't meet, the touching
/// point twice if tangent. Looking from the first center toward the second,
/// the right-hand point is first.
fn circle_circle((c1, r1): (P2, f64), (c2, r2): (P2, f64)) -> Vec<P2> {
    let d = norm(&sub(c1, c2));
    if d < 1e-10 {
        log::warn!("circle_circle: the circles are concentric");
        return Vec::new();
    }
    let diff = sub(c2, c1);
    let u = [diff[0] / d, diff[1] / d];
    let n = perp(u);
    let x = (r1 * r1 - r2 * r2 + d * d) / (2.0 * d);
    let mut y_sq = r1 * r1 - x * x;
    if y_sq.abs() <= 1e-10 * r1 * r1 {
        y_sq = 0.0; // tangent, up to rounding either way
    } else if y_sq < 0.0 {
        log::warn!("circle_circle: the circles do not intersect");
        return Vec::new();
    }
    let y = y_sq.sqrt();
    let base = add(c1, scale(x, u));
    vec![sub(base, scale(y, n)), add(base, scale(y, n))]
}

/// math_utilities.intersect: dispatch the various call shapes to the
/// scan-and-bisect root finder.
fn intersect(args: &[Value], ctx: &mut ExpressionContext) -> Result<Value, EvalError> {
    let seed = args.get(1).and_then(|v| v.as_num().ok());
    let interval = args.get(2).and_then(|v| v.as_vec_f64().ok());
    let interval = interval.map(|v| [v[0], v[1]]);

    // two lines: intersect((p1,p2),(q1,q2))
    if let Value::Array(items) = &args[0] {
        if items.first().map(|i| i.rank() >= 2).unwrap_or(false) {
            return line_intersection(&args[0], ctx);
        }
        // (f, y_value) or (f, g)
        if items.len() == 2 {
            let seed = seed.ok_or_else(|| err("intersect(): needs a seed"))?;
            if let Ok(y) = items[1].as_num() {
                let f = items[0].clone();
                return intersect_fn(
                    &mut |x, ctx| Ok(call_value(&f, &[Value::Num(x)], ctx)?.as_num()? - y),
                    seed,
                    interval,
                    ctx,
                );
            }
            let f = items[0].clone();
            let g = items[1].clone();
            return intersect_fn(
                &mut |x, ctx| {
                    Ok(call_value(&f, &[Value::Num(x)], ctx)?.as_num()?
                        - call_value(&g, &[Value::Num(x)], ctx)?.as_num()?)
                },
                seed,
                interval,
                ctx,
            );
        }
    }
    // zero of a single function
    let seed = seed.ok_or_else(|| err("intersect(): needs a seed"))?;
    let f = args[0].clone();
    intersect_fn(
        &mut |x, ctx| call_value(&f, &[Value::Num(x)], ctx)?.as_num(),
        seed,
        interval,
        ctx,
    )
}

/// The scan-and-bisect root finder from math_utilities.intersect.
fn intersect_fn(
    f: &mut dyn FnMut(f64, &mut ExpressionContext) -> Result<f64, EvalError>,
    seed: f64,
    interval: Option<[f64; 2]>,
    ctx: &mut ExpressionContext,
) -> Result<Value, EvalError> {
    let bbox = ctx.env_bbox.unwrap_or([0.0, 0.0, 1.0, 1.0]);
    let width = bbox[2] - bbox[0];
    let height = bbox[3] - bbox[1];
    let tolerance = 1e-6 * height;
    let upper = bbox[3] + height;
    let lower = bbox[1] - height;
    let interval = interval.unwrap_or([bbox[0], bbox[2]]);

    let x0 = seed;
    let y0 = f(x0, ctx)?;
    if y0.abs() < tolerance {
        return Ok(Value::Num(x0));
    }

    let dx = 0.002 * width;
    let mut x = x0;
    let mut x_left = f64::NEG_INFINITY;
    while x >= interval[0] {
        x -= dx;
        let y = match f(x, ctx) {
            Ok(y) => y,
            Err(_) => break,
        };
        if y > upper || y < lower {
            break;
        }
        if y.abs() < tolerance {
            x_left = x;
            break;
        }
        if y * y0 < 0.0 {
            x_left = x;
            break;
        }
    }
    if x_left != f64::NEG_INFINITY && (f(x_left, ctx)? - f(x_left + dx, ctx)?).abs() > height {
        x_left = f64::NEG_INFINITY;
    }

    let mut x = x0;
    let mut x_right = f64::INFINITY;
    while x <= interval[1] {
        x += dx;
        let y = match f(x, ctx) {
            Ok(y) => y,
            Err(_) => break,
        };
        if y > upper || y < lower {
            break;
        }
        if y.abs() < tolerance {
            x_right = x;
            break;
        }
        if y * y0 < 0.0 {
            x_right = x;
            break;
        }
    }
    if x_right != f64::INFINITY && (f(x_right, ctx)? - f(x_right - dx, ctx)?).abs() > height {
        x_right = f64::INFINITY;
    }

    if x_left < interval[0] && x_right > interval[1] {
        return Ok(Value::Num(x0));
    }

    let (mut x1, mut x2);
    if x_left < interval[0] {
        x2 = x_right;
        x1 = x_right - dx;
    } else if x_right > interval[1] {
        x2 = x_left + dx;
        x1 = x_left;
    } else if (x0 - x_right).abs() < (x0 - x_left).abs() {
        x1 = x_right - dx;
        x2 = x_right;
    } else {
        x1 = x_left;
        x2 = x_left + dx;
    }

    for _ in 0..8 {
        let mid = (x1 + x2) / 2.0;
        if f(mid, ctx)? * f(x1, ctx)? < 0.0 {
            x2 = mid;
        } else {
            x1 = mid;
        }
    }
    Ok(Value::Num((x1 + x2) / 2.0))
}

/// Python `==` for the values that appear in CSV columns (numbers, strings).
fn values_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Num(x), Value::Num(y)) => x == y,
        (Value::Str(x), Value::Str(y)) => x == y,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        _ => false,
    }
}

/// Richardson-extrapolated derivative over Values, so vector-valued functions
/// (splines, curves) differentiate componentwise like numpy arrays do.
pub fn value_derivative(
    f: &Value,
    a: f64,
    ctx: &mut ExpressionContext,
) -> Result<Value, EvalError> {
    use crate::evaluator::ast::BinOp;
    let h = 0.1;
    let fa = call_value(f, &[Value::Num(a)], ctx)?;
    let mut estimates: Vec<Value> = Vec::with_capacity(4);
    for i in 0..4u32 {
        let delta = h / f64::from(2u32.pow(i));
        let f_ahead = call_value(f, &[Value::Num(a + delta)], ctx)?;
        let diff = crate::value::binop(BinOp::Sub, &f_ahead, &fa)?;
        estimates.push(crate::value::binop(BinOp::Div, &diff, &Value::Num(delta))?);
    }
    let mut j = 1i32;
    while estimates.len() > 1 {
        let mut next = Vec::with_capacity(estimates.len() - 1);
        for i in 0..estimates.len() - 1 {
            let delta = crate::value::binop(BinOp::Sub, &estimates[i + 1], &estimates[i])?;
            let correction =
                crate::value::binop(BinOp::Div, &delta, &Value::Num(2f64.powi(j) - 1.0))?;
            next.push(crate::value::binop(
                BinOp::Add,
                &estimates[i + 1],
                &correction,
            )?);
        }
        estimates = next;
        j += 1;
    }
    Ok(estimates.remove(0))
}

fn checked_log(x: f64, f: impl Fn(f64) -> f64) -> Result<Value, EvalError> {
    if x <= 0.0 {
        return Err(err(format!("math domain error: log({x})")));
    }
    Ok(Value::Num(f(x)))
}

fn norm(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

fn nums_to_value(iter: impl Iterator<Item = f64>) -> Value {
    Value::Array(iter.map(Value::Num).collect())
}

fn binomial(n: u64, k: u64) -> f64 {
    if k > n {
        return 0.0;
    }
    let k = k.min(n - k);
    let mut result = 1f64;
    for i in 0..k {
        result = result * (n - i) as f64 / (i + 1) as f64;
    }
    result.round()
}

fn abs_value(v: &Value) -> Result<Value, EvalError> {
    // Python's abs() on an ndarray is elementwise
    match v {
        Value::Array(items) => {
            let items: Result<Vec<_>, _> = items.iter().map(abs_value).collect();
            Ok(Value::Array(items?))
        }
        _ => Ok(Value::Num(v.as_num()?.abs())),
    }
}

/// Port of math_utilities.evaluate_bezier (quadratic and cubic).
fn evaluate_bezier(controls: &Value, t: f64) -> Result<Value, EvalError> {
    let controls = match controls {
        Value::Array(items) => items,
        other => return Err(err(format!("evaluate_bezier(): bad controls {other:?}"))),
    };
    let n = controls.len();
    let coefficients: &[f64] = match n {
        3 => &[1.0, 2.0, 1.0],
        4 => &[1.0, 3.0, 3.0, 1.0],
        _ => return Err(err("evaluate_bezier(): need 3 or 4 control points")),
    };
    let dim = controls[0].as_vec_f64()?.len();
    let mut sum = vec![0.0; dim];
    for (j, control) in controls.iter().enumerate() {
        let point = control.as_vec_f64()?;
        let weight = coefficients[j] * (1.0 - t).powi((n - j - 1) as i32) * t.powi(j as i32);
        for (acc, c) in sum.iter_mut().zip(&point) {
            *acc += weight * c;
        }
    }
    Ok(nums_to_value(sum.into_iter()))
}

/// Port of math_utilities.eulers_method: rows are [t, *y].
fn eulers_method(
    f: &Value,
    t0: f64,
    y0: Value,
    t1: f64,
    n: usize,
    ctx: &mut ExpressionContext,
) -> Result<Value, EvalError> {
    use crate::evaluator::ast::BinOp;
    let h = (t1 - t0) / n as f64;
    let row = |t: f64, y: &Value| -> Value {
        let mut cells = vec![Value::Num(t)];
        match y {
            Value::Array(items) => cells.extend(items.iter().cloned()),
            other => cells.push(other.clone()),
        }
        Value::Array(cells)
    };

    let mut t = t0;
    let mut y = y0;
    let mut points = vec![row(t, &y)];
    for _ in 0..n {
        let dy = call_value(f, &[Value::Num(t), y.clone()], ctx)?;
        let step = crate::value::binop(BinOp::Mult, &dy, &Value::Num(h))?;
        y = crate::value::binop(BinOp::Add, &y, &step)?;
        t += h;
        points.push(row(t, &y));
    }
    Ok(Value::Array(points))
}

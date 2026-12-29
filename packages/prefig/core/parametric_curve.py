## Add a graphical element describing a parametric curve

import lxml.etree as ET
import logging
from . import user_namespace as un
from . import utilities as util
from . import math_utilities as math_util
from . import arrow

log = logging.getLogger('prefigure')
separation_tolerance = 5

def parametric_curve(element, diagram, parent, outline_group):
    diagram.apply_styles(element)

    try:
        f = un.valid_eval(element.get('function'))
    except:
        log.error(f"Error in <parametric-curve> defining function={element.get('function')}")
        return
    try:
        domain = un.valid_eval(element.get('domain'))
    except:
        log.error(f"Error in <parametric-curve> defining domain={element.get('domain')}")
        return

    arrows = int(element.get('arrows', '0'))

    N = int(element.get('N', '100'))
    point = curve_point(diagram, f)
    t = domain[0]
    dt = (domain[1]-domain[0])/N
    p = point(t)
    points = []
    if p is not None:
        points.append('M ' + util.pt2str(p))
    # Where the curve isn't defined, such as where f(t) is nan, the path
    # has a gap.  At each end of a gap, we find where the curve stops
    # being defined, as <graph> does.
    defined = p is not None
    for _ in range(N):
        t1 = t + dt
        if point(t1) is None:
            if defined:
                edge = last_defined(point, t, t1)
                points += take_step(point, t, edge - t)
            defined = False
        elif not defined:
            edge = last_defined(point, t1, t)
            points.append('M ' + util.pt2str(point(edge)))
            points += take_step(point, edge, t1 - edge)
            defined = True
        else:
            points += take_step(point, t, dt)
        t += dt

    if element.get('closed', 'no') == 'yes':
        points.append('Z')

    if arrows > 0 and element.get('arrow-location', None) is not None:
        arrow_location = un.valid_eval(element.get('arrow-location'))
        num_pts = 5
        t = arrow_location - num_pts*dt
        p = point(t)
        if p is not None:
            points.append('M ' + util.pt2str(p))
        for _ in range(num_pts):
            t += dt
            p = point(t)
            if p is not None:
                points.append('L ' + util.pt2str(p))

    d = ' '.join(points)

    if diagram.output_format() == 'tactile':
        element.set('stroke', 'black')
        util.set_tactile_fill(element)
    else:
        util.set_attr(element, 'stroke', 'blue')
        util.set_attr(element, 'fill', 'none')
    util.set_attr(element, 'thickness', '2')

    path = ET.Element('path')
    diagram.add_id(path, element.get('id'))
    diagram.register_svg_element(element, path)

    path.set('d', d)
    util.add_attr(path, util.get_2d_attr(element))

    element.set('cliptobbox', element.get('cliptobbox', 'yes'))
    util.cliptobbox(path, element, diagram)

    forward = 'marker-end'
    backward = 'marker-start'
    if element.get('reverse', 'no') == 'yes':
        forward, backward = backward, forward
    if arrows > 0:
        arrow.add_arrowhead_to_path(
            diagram,
            forward,
            path,
            arrow_width=element.get('arrow-width', None),
            arrow_angles=element.get('arrow-angles', None)
        )
    if arrows > 1:
        arrow.add_arrowhead_to_path(
            diagram,
            backward,
            path,
            arrow_width=element.get('arrow-width', None),
            arrow_angles=element.get('arrow-angles', None)
        )

    if outline_group is not None:
        diagram.add_outline(element, path, outline_group)
        finish_outline(element, diagram, parent)
    elif (element.get('outline', 'no') == 'yes'
          or diagram.output_format() == 'tactile'):
        diagram.add_outline(element, path, parent)
        finish_outline(element, diagram, parent)
    else:
        parent.append(path)

def finish_outline(element, diagram, parent):
    diagram.finish_outline(element,
                           element.get('stroke'),
                           element.get('thickness'),
                           element.get('fill', 'none'),
                           parent)

# How many times take_step halves a step, so a jump in the curve can't
# make it recurse forever
max_depth = 20

def curve_point(diagram, f):
    """A function of t giving the curve's point in SVG coordinates, or
    None where the curve isn't defined."""
    f = util.real_valued(f)
    def point(t):
        try:
            return diagram.transform(f(t))
        except:
            return None
    return point

def last_defined(point, good, bad):
    """Where the curve stops being defined between the parameters good,
    where it is defined, and bad, where it isn't."""
    for _ in range(8):
        middle = (good + bad) / 2
        if point(middle) is None:
            bad = middle
        else:
            good = middle
    return good

def take_step(point, t0, dt, depth=0):
    """The path from t0 to t0+dt, halving the step until consecutive
    points are close.  A point where the curve isn't defined breaks the
    path."""
    last_p = point(t0)
    p = point(t0 + dt)
    if p is None:
        return []
    if last_p is None:
        return ['M ' + util.pt2str(p)]
    if (math_util.length(p - last_p) < separation_tolerance
            or depth >= max_depth):
        return ['L ' + util.pt2str(p)]
    dt /= 2
    return (take_step(point, t0, dt, depth+1) +
            take_step(point, t0+dt, dt, depth+1))

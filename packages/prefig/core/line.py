import lxml.etree as ET
import numpy as np
import math
import logging
from . import utilities as util
from . import math_utilities as math_util
from . import user_namespace as un
import copy
from . import arrow
from . import group
from . import label
from . import CTM

log = logging.getLogger('prefigure')

# Process a line XML element into an SVG line element
def line(element, diagram, parent, outline_group):
    diagram.apply_styles(element)
    endpts_from_diagram = diagram.get_source_data(element, 'endpoints')
    if endpts_from_diagram is not None:
        endpts = endpts_from_diagram
        p1, p2 = endpts
        eval_endpts = False
    else:
        endpts = element.get('endpoints', None)
        eval_endpts = True
    if endpts is None:
        try:
            p1 = un.valid_eval(element.get('p1'))
        except:
            log.error(f"Error in <line> parsing p1={element.get('p1')}")
            return
        try:
            p2 = un.valid_eval(element.get('p2'))
        except:
            log.error(f"Error in <line> parsing p2={element.get('p2')}")
            return
    else:
        try:
            if eval_endpts:
                p1, p2 = un.valid_eval(endpts)
        except:
            log.error(f"Error in <line> parsing endpoints={element.get('endpoints')}")
            return

    endpoint_offsets = None
    if element.get('infinite', 'no') == 'yes':
        p1, p2 = infinite_line(p1, p2, diagram)
        if p1 is None:  # the line doesn't hit the bounding box
            return
    else:
        if element.get('extent', None) is not None:
            try:
                extent = element.get('extent')
                t1, t2 = un.valid_eval(extent)
                diff = p2 - p1
                p1, p2 = t1 * diff + p1, t2 * diff + p1
            except:
                log.error(f"Error parsing extents attribute of a <line> element: {extent}")
        endpoint_offsets = element.get('endpoint-offsets', None)
        if endpoint_offsets is not None:
            try:
                endpoint_offsets = un.valid_eval(endpoint_offsets)
            except:
                log.error(f"Error in <line> parsing endpoint-offsets={element.get('endpoint-offsets')}")
                return

    line = mk_line(p1, p2, diagram, element.get('id', None), 
                   endpoint_offsets=endpoint_offsets)
    diagram.register_svg_element(element, line)
    # we need to hold on to the endpoints in case the line is labelled
    # these are endpoints in SVG coordinates
    x1 = float(line.get('x1'))
    x2 = float(line.get('x2'))
    y1 = float(line.get('y1'))
    y2 = float(line.get('y2'))

    q1 = np.array((x1, y1))
    q2 = np.array((x2, y2))
    diagram.save_data(element, {'q1': q1, 'q2': q2})

    decorations = element.get('decorations') is not None
    util.set_attr(element, 'thickness', '2')
    thickness = un.valid_eval(element.get('thickness'))
    if decorations:
        decoration_path = ET.Element('path')
        decoration_path_id = line.get('id')+'-decorations'
        decoration_path.set('id', decoration_path_id)
        d = ""
        diff = q2 - q1
        length = math_util.length(diff)
        angle = math.atan2(diff[1], diff[0])
        ctm = CTM.CTM()
        ctm.translate(*q1)
        ctm.rotate(angle, units="radians")
        for c in element.get('decorations'):
            if c == '[':
                if diagram.output_format() == 'tactile':
                    sw = 6
                    sh = 9
                else:
                    sw = 2
                    sh = 3
                w = sw*thickness
                h = sh*thickness
                p1 = ctm.transform((w,h))
                p2 = ctm.transform((0,h))
                p3 = ctm.transform((0,-h))
                p4 = ctm.transform((w,-h))
                d += 'M ' + f"{p1[0]} {p1[1]} "
                d += 'L ' + f"{p2[0]} {p2[1]} "
                d += 'L ' + f"{p3[0]} {p3[1]} "
                d += 'L ' + f"{p4[0]} {p4[1]} "
            elif c == ']':
                if diagram.output_format() == 'tactile':
                    sw = 6
                    sh = 9
                else:
                    sw = 2
                    sh = 3
                w = sw*thickness
                h = sh*thickness
                p1 = ctm.transform((length-w,h))
                p2 = ctm.transform((length,h))
                p3 = ctm.transform((length,-h))
                p4 = ctm.transform((length-w,-h))
                d += 'M ' + f"{p1[0]} {p1[1]} "
                d += 'L ' + f"{p2[0]} {p2[1]} "
                d += 'L ' + f"{p3[0]} {p3[1]} "
                d += 'L ' + f"{p4[0]} {p4[1]} "
            elif c == ')':
                if diagram.output_format() == 'tactile':
                    sw = 3
                    sh = 9
                else:
                    sw = 1
                    sh = 3
                w = sw*thickness
                h = sh*thickness
                b = 4.25*sw*thickness
                p1 = ctm.transform((length-w,-h))
                p2 = (b, b)
                p3 = ctm.transform((length-w, h))
                d += 'M ' + f"{p1[0]} {p1[1]} "
                d += 'A ' + f"{p2[0]} {p2[1]} 0 0,1 "
                d += f"{p3[0]} {p3[1]} "
            elif c == '(':
                if diagram.output_format() == 'tactile':
                    sw = 3
                    sh = 9
                else:
                    sw = 1
                    sh = 3
                w = sw*thickness
                h = sh*thickness
                b = 4.25*sw*thickness
                p1 = ctm.transform((w,h))
                p2 = (b, b)
                p3 = ctm.transform((w,-h))
                d += 'M ' + f"{p1[0]} {p1[1]} "
                d += 'A ' + f"{p2[0]} {p2[1]} 0 0,1 "
                d += f"{p3[0]} {p3[1]} "
            else:
                log.error(f"{c} is not a valid decoration on a line")
                continue
        decoration_path.set('d', d)

    # now add the graphical attributes
    util.set_attr(element, 'stroke', 'black')
    if diagram.output_format() == 'tactile':
        element.set('stroke', 'black')
    util.add_attr(line, util.get_1d_attr(element))
    if decorations:
        util.add_attr(decoration_path, util.get_1d_attr(element))

    arrows = int(element.get('arrows', '0'))
    forward = 'marker-end'
    backward = 'marker-start'
    if element.get('reverse', 'no') == 'yes':
        forward, backward = backward, forward

    # we may need to adjust the endpoints to account for the arrowheads
    if arrows > 0:
        arrow_id = arrow.add_arrowhead_to_path(
            diagram,
            forward,
            line,
            arrow_width=element.get('arrow-width', None),
            arrow_angles=element.get('arrow-angles', None)
        )
        p0 = np.array((x1, y1))
        p1 = np.array((x2, y2))
        diff = p1 - p0
        length = math_util.length(diff)
        angle = math.atan2(diff[1], diff[0])
        arrow_length = thickness * arrow.get_arrow_length(arrow_id)
        shortened_length = length - arrow_length
        p1 = shortened_length*np.array((math.cos(angle), math.sin(angle))) + p0
        line.set('x2', util.float2str(p1[0]))
        line.set('y2', util.float2str(p1[1]))
    if arrows > 1:
        arrow.add_arrowhead_to_path(
            diagram,
            backward,
            line,
            arrow_width=element.get('arrow-width', None),
            arrow_angles=element.get('arrow-angles', None)
        )
        p0 += arrow_length * np.array((math.cos(angle),math.sin(angle)))
        line.set('x1', util.float2str(p0[0]))
        line.set('y1', util.float2str(p0[1]))

    if element.get('additional-arrows', None) is not None:
        additional = un.valid_eval(element.get('additional-arrows'))
        if not isinstance(additional, np.ndarray):
            additional = np.array([additional])
        list_additional = list(additional)
        list_additional.sort()

        line.tag = "path"
        cmds = ['M', line.get('x1'), line.get('y1')]
        p1 = np.array([float(line.get('x1')), float(line.get('y1'))])
        p2 = np.array([float(line.get('x2')), float(line.get('y2'))])
        for additional in list_additional:
            p = (1-additional)*p1 + additional*p2
            cmds += ['L', util.pt2str(p)]
        cmds += ['L', line.get('x2'), line.get('y2')]
        line.set('d', ' '.join(cmds))
        arrow.add_arrowhead_to_path(
            diagram,
            'marker-mid',
            line,
            arrow_width=element.get('arrow-width', None),
            arrow_angles=element.get('arrow-angles', None)
        )
        
    util.cliptobbox(line, element, diagram)
    has_label = label.has_label(element)
    if has_label or decorations:
        parent = ET.SubElement(parent, 'g')
        parent.set('id', line.get('id'))
        line.attrib.pop('id')
        if has_label:
            add_label(element, diagram, parent)

    if outline_group is not None:
        diagram.add_outline(element, line, outline_group)
        if decorations:
            diagram.add_outline(element, decoration_path, outline_group,
                                id=decoration_path_id)
        finish_outline(element, diagram, parent)
        if decorations:
            finish_outline(element, diagram, parent,
                           id=decoration_path_id)
    elif (element.get('outline', 'no') == 'yes'
            or diagram.output_format() == 'tactile'):
        diagram.add_outline(element, line, parent)
        if decorations:
            diagram.add_outline(element, decoration_path, parent,
                                id = decoration_path_id)
        finish_outline(element, diagram, parent)
        if decorations:
            finish_outline(element, diagram, parent,
                           id=decoration_path_id)
    else:
        parent.append(line)
        if decorations:
            parent.append(decoration_path)

def finish_outline(element, diagram, parent, id=None):
    diagram.finish_outline(element,
                           element.get('stroke'),
                           element.get('thickness'),
                           element.get('fill', 'none'),
                           parent,
                           id=id)

# We'll be adding lines in other places so we'll use this more widely
def mk_line(p0, p1, diagram, id = None, endpoint_offsets = None, user_coords = True):
    line = ET.Element('line')
    diagram.add_id(line, id)
    if user_coords:
        p0 = diagram.transform(p0)
        p1 = diagram.transform(p1)
    if endpoint_offsets is not None:
        if len(endpoint_offsets.shape) == 1:
            u = math_util.normalize(p1-p0)
            p0 = p0 + endpoint_offsets[0] * u
            p1 = p1 + endpoint_offsets[1] * u
        else:
            p0[0] += endpoint_offsets[0][0]
            p0[1] -= endpoint_offsets[0][1]
            p1[0] += endpoint_offsets[1][0]
            p1[1] -= endpoint_offsets[1][1]

    line.set('x1', util.float2str(p0[0]))
    line.set('y1', util.float2str(p0[1]))
    line.set('x2', util.float2str(p1[0]))
    line.set('y2', util.float2str(p1[1]))
    return line

# if a line is "infinite," find the points where it intersects the bounding box
def infinite_line(p0, p1, diagram, slope = None):
    ctm, bbox = diagram.ctm_stack[-1]
    p0 = np.array(p0)
    p1 = np.array(p1)
    if slope is not None:
        p = p0
        v = np.array([1, slope])
    else:
        p = p0
        v = p1 - p0
    t_max = math.inf
    t_min = -math.inf
    if v[0] != 0:
        t0 = (bbox[0]-p[0])/v[0]
        t1 = (bbox[2]-p[0])/v[0]
        if t0 > t1:
            t0, t1 = t1, t0
        t_max = min(t1, t_max)
        t_min = max(t0, t_min)
    if v[1] != 0:
        t0 = (bbox[1]-p[1])/v[1]
        t1 = (bbox[3]-p[1])/v[1]
        if t0 > t1:
            t0, t1 = t1, t0
        t_max = min(t1, t_max)
        t_min = max(t0, t_min)
    if t_min > t_max:
        return None, None
    return [p + t * v for t in [t_min, t_max]]

def add_label(element, diagram, parent):
    # Now we'll create a new XML element describing the label
    el = copy.deepcopy(element)
    el.tag = 'label'
    # the copy keeps the element's id, which the label mustn't repeat
    el.attrib.pop('id', None)

    data = diagram.retrieve_data(element)
    q1 = data['q1']
    q2 = data['q2']

    label_location = un.valid_eval(element.get("label-location", "0.5"))
    if label_location < 0:
        label_location = -label_location
        q1, q2 = q2, q1

    el.set('user-coords', 'no')
    diff = q2 - q1
    d = math_util.length(diff)
    angle = math.degrees(math.atan2(diff[1], diff[0]))
    if diagram.output_format() == "tactile":
        anchor = q1 + label_location * diff
        el.set("anchor", f"({anchor[0]}, {anchor[1]})")
        direction = (diff[1], diff[0])
        alignment = label.get_alignment_from_direction(direction)
        el.set("alignment", alignment)
        label.label(el, diagram, parent)
    else:
        tform = CTM.translatestr(*q1)
        tform += ' ' + CTM.rotatestr(-angle)
        distance = d * label_location
        g = ET.SubElement(parent, "g")
        g.set("transform", tform)
        el.set("anchor", f"({distance},0)")
        alignment = element.get('alignment', 'north')
        el.set("alignment", alignment)
        label.label(el, diagram, g)

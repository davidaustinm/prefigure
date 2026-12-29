import lxml.etree as ET
import logging
import numpy as np
import base64
import lxml.etree as ET
from . import user_namespace as un
from . import group
from . import utilities as util
from . import CTM

log = logging.getLogger('prefigure')

type_dict = {'jpg':'jpeg',
             'jpeg':'jpeg',
             'png':'png',
             'gif':'gif',
             'svg':'svg'}

def image(element, diagram, parent, outline_group):
    diagram.apply_styles(element)
    if len(element) == 0:
        log.error("An <image> must contain content to replace the image in a tactile build")
        return;

    if diagram.output_format() == 'tactile':
        element.tag = 'group'
        group.group(element, diagram, parent, outline_group)
        return

    source = element.get('source', None)
    if source is None:
        log.error("An <image> needs a @source attribute")
        return
    try:
        ll = un.valid_eval(element.get('lower-left', '(0,0)'))
        dims = un.valid_eval(element.get('dimensions', '(1,1)'))
        center = element.get('center', None)
        if center is not None:
            center = un.valid_eval(center)
            ll = center - 0.5 * dims
        else:
            center = ll + 0.5*dims
        rotation = un.valid_eval(element.get('rotate', '0'))
        scale = un.valid_eval(element.get('scale', '1'))
    except:
        log.error("Error parsing placement data in an <image>")
        return

    file_type = None
    if element.get('filetype', None) is not None:
        file_type = type_dict.get(element.get('filetype'), None)
    if file_type is None:
        suffix = source.split('.')[-1]
        file_type = type_dict.get(suffix, None)
    if file_type is None:
        log.error(f"Cannot determine the type of image in {source}")
        return

    ll_svg = diagram.transform(ll)
    ur_svg = diagram.transform(ll + dims)
    center_svg = diagram.transform(center)
    width, height = ur_svg - ll_svg
    height = -height

    if diagram.get_environment() == 'pretext':
        source = 'data/' + source
    else:
        assets_dir = diagram.get_external()
        if assets_dir is not None:
            assets_dir = assets_dir.strip()
            if assets_dir[-1] != '/':
                assets_dir += '/'
            source = assets_dir + source

    opacity = element.get('opacity', None)
    if opacity is not None:
        opacity = un.valid_eval(opacity)
    try:
        with open(source, "rb") as image_file:
            contents = image_file.read()
    except OSError:
        log.error(f"Unable to read the image file {source}")
        return

    if file_type == 'svg':
        try:
            svg_text = contents.decode('utf-8')
        except UnicodeDecodeError:
            log.error(f"The image file {source} is not UTF-8 text")
            return
        try:
            svg_root = ET.fromstring(svg_text.encode('utf-8'))
        except ET.XMLSyntaxError:
            log.error(f"Unable to parse the SVG image {source}")
            return
        svg_width = svg_root.get('width', None)
        svg_height = svg_root.get('height', None)

        object = ET.SubElement(parent, 'foreignObject')
        object.set('x', util.float2str(center_svg[0]-width/2))
        object.set('y', util.float2str(center_svg[1]-height/2))
        object.set('width', util.float2str(width))
        object.set('height', util.float2str(height))
        svg_root.set('width', '100%')
        svg_root.set('height', '100%')
        if svg_root.get('viewBox', None) is None:
            svg_root.set('viewBox', f"0 0 {svg_width} {svg_height}")
        object.append(svg_root)
        diagram.add_id(object, element.get('id'))
        svg_root.attrib.pop('id', None)
        if opacity is not None:
            object.set('opacity', util.float2str(opacity))
        return

    image_el = ET.SubElement(parent, 'image')
    diagram.register_svg_element(element, image_el)
    image_el.set('x', util.float2str(-width/2))
    image_el.set('y', util.float2str(-height/2))
    image_el.set('width', util.float2str(width))
    image_el.set('height', util.float2str(height))
    if opacity is not None:
        image_el.set('opacity', util.float2str(opacity))
    diagram.add_id(image_el, element.get('id'))

    encoded_string = base64.b64encode(contents).decode('utf-8')
    ref = f"data:image/{file_type};base64,{encoded_string}"
    image_el.set('href', ref)

    transform_pieces = [CTM.translatestr(*center_svg)]

    if isinstance(scale, np.ndarray):
        transform_pieces.append(CTM.scalestr(*scale))
    elif scale != '1':
        transform_pieces.append(f"scale({scale})")
            
    if rotation != 0:
        transform_pieces.append(f"rotate({-rotation})")

    image_el.set('transform', ' '.join(transform_pieces))
    
def qr_code(element, diagram, parent, outline_group):
    diagram.apply_styles(element)
    text = element.text
    if text is None:
        log.error('A <qr-code> element needs text')
        return
    text = text.strip()

    import segno
    qr = segno.make(text, error='H')
    matrix = qr.matrix
    qr_size = len(matrix)

    try:
        ll = un.valid_eval(element.get('lower-left', '(0,0)'))
        dims = un.valid_eval(element.get('dimensions', '(1,1)'))
        center = element.get('center', None)
        if center is not None:
            center = un.valid_eval(center)
            ll = center - 0.5 * dims
        else:
            center = ll + 0.5 * dims
    except:
        log.error("Error parsing placement data in a <qr-code>")
        return

    if diagram.output_format() == 'tactile':
        element.tag = 'group'
        label_el = ET.SubElement(element, 'label')
        label_el.text = "A QR code"
        element.text = None
        label_el.set('anchor', f"({center[0]},{center[1]})")
        label_el.set('alignment', 'c')
        group.group(element, diagram, parent, outline_group)
        return

    ll_svg = diagram.transform(ll)
    ur_svg = diagram.transform(ll + dims)
    width = ur_svg[0] - ll_svg[0]
    height = ll_svg[1] - ur_svg[1]

    fitted = min(width, height)
    s = fitted / qr_size
    x_offset = ll_svg[0] + (width - fitted) / 2
    y_offset = ur_svg[1] + (height - fitted) / 2

    d_parts = []
    for row_idx, row in enumerate(matrix):
        col = 0
        while col < qr_size:
            if row[col]:
                start = col
                while col < qr_size and row[col]:
                    col += 1
                d_parts.append(f"M{start} {row_idx + 0.5}h{col - start}")
            else:
                col += 1

    g_el = ET.SubElement(parent, 'g')
    g_el.set('transform', f"translate({util.float2str(x_offset)},{util.float2str(y_offset)}) scale({util.float2str(s)},{util.float2str(s)})")
    diagram.add_id(g_el, element.get('id'))

    path_el = ET.SubElement(g_el, 'path')
    path_el.set('stroke', '#000')
    path_el.set('fill', 'none')
    path_el.set('d', ' '.join(d_parts))

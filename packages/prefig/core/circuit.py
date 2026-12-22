import lxml.etree as ET
import logging
import numpy as np
from . import user_namespace as un
from . import utilities as util
from . import math_utilities as math_util
from . import CTM
from . import circuit_geometry

log = logging.getLogger('prefigure')

tags = {
    'node': circuit_geometry.shapes.node,
    'ground': circuit_geometry.shapes.ground,
    'battery': circuit_geometry.shapes.battery,
    'op-amp': circuit_geometry.shapes.op_amp,
    'dc-current-source': circuit_geometry.shapes.dc_current_source,
    'diode': circuit_geometry.shapes.diode,
    'transistor': circuit_geometry.shapes.transistor,
    'vcc': circuit_geometry.shapes.voltage_rail,
    'vee': circuit_geometry.shapes.voltage_rail,
    'connection': circuit_geometry.connections.connection,
}

# Process a circuit tag
def circuit(element, diagram, parent, outline_group):
    convention = element.get('convention', 'US')
    scale = 20 * un.valid_eval(element.get('scale', '1'))
    data = {
        'convention': convention,
        'scale': scale,
    }
    for child in element:
        if isinstance(child, (ET._Comment, ET._ProcessingInstruction)):
            continue
        function = tags.get(child.tag, None)
        if function is None:
            log.error(f"{child.tag} element is not allowed in a <circuit>")
            continue
        diagram.apply_styles(child)
        function(child, diagram, parent, data)


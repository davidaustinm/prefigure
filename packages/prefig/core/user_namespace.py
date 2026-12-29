import ast
import math
import logging
import numpy as np
from . import math_utilities
from . import calculus
from math import *
from .math_utilities import *

# Allow authors to perform some mathematical operations and to define
# some quantities in a safe way.  This essentially defines a namespace
# available to authors.  We use an abstract syntax tree (AST) to
# parse an author-generated expression and check that it only uses
# safe python operations.  We also replace any lists or tuples with
# equivalent numpy arrays

logger = logging.getLogger('prefigure')

inf = np.inf
__breaks = None
__delta_on = False

# Record built-in python functions and constants as allowed
functions = {x for x in dir(math) + dir(math_utilities) if not "__" in x}.difference({'e', 'pi'})
functions.add('max')
functions.add('min')
functions.add('round')
functions.add('abs')
variables = {'e', 'pi', 'inf'}

# The largest denominator __pf_pow recognizes in an exponent
POW_MAX_DENOMINATOR = 100

def _rational_exponent(b):
    """The fraction p/q, with q <= POW_MAX_DENOMINATOR, that the float b
    represents, or None.  b must agree with p/q to machine precision, as
    1/3 does, so an exponent like 0.3333 is not treated as 1/3.  The
    convergents of b's continued fraction are the candidates."""
    tolerance = 1e-12 * max(1, abs(b))
    p_prev, p = 1, math.floor(b)
    q_prev, q = 0, 1
    remainder = b - p
    while abs(p / q - b) > tolerance:
        if remainder == 0:
            return None
        x = 1 / remainder
        term = math.floor(x)
        remainder = x - term
        p_prev, p = p, term * p + p_prev
        q_prev, q = q, term * q + q_prev
        if q > POW_MAX_DENOMINATOR:
            return None
    return p, q

def _real_pow(a, b):
    """a**b for a real a < 0 and a finite b that isn't a whole number:
    the real root when b is p/q with q odd, and nan otherwise."""
    fraction = _rational_exponent(b)
    if fraction is None or fraction[1] % 2 == 0:
        return np.nan
    magnitude = (-a) ** b
    return -magnitude if fraction[0] % 2 == 1 else magnitude

def __pf_pow(a, b):
    """a**b, as authors write a^b or a**b.  A negative base with a
    rational exponent whose denominator is odd gives the real root, as
    (-8)^(1/3) = -2.  Any other negative base with an exponent that isn't
    a whole number gives nan, never a complex number."""
    if np.ndim(a) == 0 and np.ndim(b) == 0:
        try:
            ordinary = (a >= 0 or not math.isfinite(b)
                        or float(b).is_integer())
        except TypeError:
            # not real numbers, such as complex numbers
            ordinary = True
        if ordinary:
            return a ** b
        return _real_pow(float(a), float(b))

    with np.errstate(invalid='ignore'):
        result = a ** b
    if not isinstance(result, np.ndarray) or result.dtype.kind != 'f':
        return result
    a, b = np.broadcast_arrays(a, b)
    for index in zip(*np.nonzero(np.isnan(result))):
        a_i, b_i = float(a[index]), float(b[index])
        if a_i < 0 and math.isfinite(b_i) and not b_i.is_integer():
            result[index] = _real_pow(a_i, b_i)
    return result

# pow(a, b) agrees with a^b
pow = __pf_pow

# Transforms an AST by wrapping any List or Tuple inside a numpy array,
# and replacing a**b with __pf_pow(a, b)
class TransformList(ast.NodeTransformer):
    def visit_BinOp(self, node):
        self.generic_visit(node)
        if isinstance(node.op, ast.Pow):
            return ast.Call(
                func=ast.Name(id='__pf_pow', ctx=ast.Load()),
                args=[node.left, node.right],
                keywords=[])
        return node

    def visit_Tuple(self, node):
        return self.visit_List(node)
    def visit_List(self, node):
        if isinstance(node, (ast.List, ast.Tuple)):
            # descend the ast and visit each of the children
            node.elts = [self.visit(elt) for elt in node.elts]
            # now wrap a tuple or list in a numpy array
            return ast.Call(
                func=ast.Attribute(
                    value=ast.Name(id='np', ctx=ast.Load()),
                    attr='array',
                    ctx=ast.Load()),
                args=[node],
                keywords=[])

        else:
            return node

# Evaluate a safe expression after transforming the AST as above
def transform_eval(expr):
    tree = ast.parse(expr, mode='eval')
    transformed_tree = TransformList().visit(tree)
    ast.fix_missing_locations(transformed_tree)
    try:
        return eval(compile(transformed_tree, '', 'eval'))
    except ValueError:
        # there is an inhomogeneous numpy array
        # we've validated already so we'll just evaluate the original expr
        return eval(expr)

# validate an individual node inside an AST.  These are the allowed
# python constructions.  This function will be called recursively on
# each node of the tree
def validate_node(node, args=None):
    if isinstance(node, ast.Constant):
        return True
    if isinstance(node, ast.Expression):
        return validate_node(node.body, args)
    if isinstance(node, ast.Starred):
        return validate_node(node.value)
    if isinstance(node, ast.Name):
        if node.id in variables:
            return True
        if args is not None and node.id in args:
            return True
        raise SyntaxError(f"Unrecognized name: {node.id}")
    if isinstance(node, (ast.List, ast.Tuple)):
        return all([validate_node(elt, args) for elt in node.elts])
    if isinstance(node, ast.Dict):
        for key in node.keys:
            if not validate_node(key):
                logger.error(f'Illegal key in dictionary: {key}')
                return False
        for value in node.values:
            if not validate_node(value):
                logger.error(f'Illegal value in dictionary: {value}')
                return False
        return True
    if isinstance(node, ast.BinOp):
        return validate_node(node.left, args) and validate_node(node.right, args)
    if isinstance(node, ast.UnaryOp):
        return validate_node(node.operand, args)
    if isinstance(node, ast.Subscript):
        return validate_node(node.value, args) and validate_node(node.slice, args)
    if isinstance(node, ast.Index):
        return validate_node(node.value)
    if isinstance(node, ast.Call):
        if node.func.id in functions:
            return all([validate_node(arg, args) for arg in node.args])
        logger.error(f"Unknown function in evaluation: {node.func.id}")
        return False
    logger.error(f"Unrecognized construction in evaluation")
    return False

# Validate an expression by sending the AST's root to validate_node
# and traversing the tree recursively
def validate(s, args=None):
    tree = ast.parse(s, mode='eval')
    return validate_node(tree, args)

# Validate and then evaluate a valid expression.  This function
# will be called from other parts of the project.
def valid_eval(s, name=None, substitution=True):
    if s is None:
        logger.error(f"Evaluating an empty object.")
        raise SyntaxError(f'Evaluating an empty object.  Perhaps there is a required attribute that is missing')
    if substitution:
        s = s.replace('^', '**')
    equal = s.find('=')
    if s.strip()[0] == r'#':  # it's a color
        return s
    if s.strip().startswith('rgb'): # it's a color
        colors = s.strip()[3:]
        if validate(colors):
            try:
                r, g, b = [int(c) for c in transform_eval(colors)]
                return f"rgb({r},{g},{b})"
            except:
                logger.error(f"Unsafe evaluation in rgb: {s}")
                raise SyntaxError(f"Unsafe evaluation in rgb: {s}")
        else:
            logger.error(f"Unsafe evaluation in rgb: {s}")
            raise SyntaxError(f"Unsafe evaluation in rgb: {s}")
        return
    # is this a function?  If so:
    if equal >= 0:
        name, expr = [field.strip() for field in s.split('=')]
        open = name.find('(')
        close = name.find(')')
        args = name[open+1: close].strip()
        name = name[:open]
        if validate(expr, args):
            cmd = 'lambda ' + args + ': ' + expr
            functions.add(name)
            variables.add(name)
            globals()[name] = transform_eval(cmd)
            return globals()[name]
        else:
            logger.error(f"Unsafe function definition: {expr}")
            raise SyntaxError(f'Unsafe function definition: {expr}')
        return
    # otherwise, it's just an expression
    else:
        if validate(s):
            value = transform_eval(s)
            if name is not None:
                variables.add(name)
                globals()[name] = value
            return value
        else:
            logger.error(f"Unsafe definition: {s}")
            raise SyntaxError(f'Unsafe definition: {s}')

# used in a definition tag
def define(expression, substitution=True):
    try:
        left, right = [side.strip() for side in expression.split("=")]
    except:
        logger.error(f"Unrecognized definition: {expression}")
        return
    if left.find('(') > 0:
        valid_eval(expression, substitution=substitution)
    else:
        valid_eval(right, left, substitution=substitution)

# retrieves and evaluates an author-defined function
def evaluate(function, a):
    return globals()[function](a)

# retrieves a one-variable function and returns its derivative
def derivative(f, name):
    globals()[name] = lambda x: calculus.derivative(f, x)
    functions.add(name)
    variables.add(name)

def enter_function(name, f):
    globals()[name] = f
    functions.add(name)
    variables.add(name)

def enter_namespace(name, value):
    globals()[name] = value
    variables.add(name)

def retrieve(name):
    return globals()[name]

def initialize_breaks():
    global __breaks
    __breaks = []

def finish_breaks():
    global __breaks
    __breaks = None

def measure_de_jump(f, t, y):
    globals()['__delta_on'] = True
    f1 = f(t, y)
    globals()['__delta_on'] = False
    f0 = f(t, y)
    return f1 - f0

def find_breaks(f, t, y):
    initialize_breaks()
    f(t, y)
    breaks = __breaks
    finish_breaks()
    return breaks

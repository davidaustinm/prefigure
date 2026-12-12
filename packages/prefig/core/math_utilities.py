import numpy as np
import math
from . import user_namespace as un
from . import calculus

import logging
logger = logging.getLogger('prefigure')

diagram = None

def set_diagram(d):
    global diagram
    diagram = d

# introduce some useful mathematical operations
#   that are meant to be available to authors

def ln(x):
    return math.log(x)

#Add other three trig functions for convenience
def sec(x):
    return 1/math.cos(x)

def csc(x):
    return 1/math.sin(x)

def cot(x):
    return 1/math.tan(x)

def dot(u, v):
    return np.dot(np.array(u), np.array(v))

def distance(p, q):
    # distance(p, q) between two points, or distance(p, L) from the
    # point p to the line L, given by two points on it
    p = np.array(p)
    q = np.array(q)
    if q.ndim == 2:
        a, b = q[0], q[1]
        v = b - a
        vv = dot(v, v)
        if vv == 0:
            # the two points of L coincide
            return length(p - a)
        f = a + dot(p - a, v) / vv * v
        return length(p - f)
    return length(p - q)

def length(u):
    return np.linalg.norm(np.array(u))

def normalize(u):
    return 1/length(u) * np.array(u)

def midpoint(u, v):
    return 0.5*(np.array(u) + np.array(v))

def angle(p, units = 'deg'):
    angle = math.atan2(p[1], p[0])
    if units == 'deg':
        return math.degrees(angle)
    return angle

def roll(array):
    array = np.array(array)
    return np.roll(array, 1, axis=0)

def choose(n,k):
    n = int(n)
    k = int(k)
    return math.comb(n, k)

def append(input, item):
    l = list(input)
    l.append(item)
    if isinstance(input, np.ndarray):
        l = np.array(l)
    return l

def chi_oo(a, b, t):
    if t > a and t < b:
        return 1
    return 0

def chi_oc(a, b, t):
    if t > a and t <= b:
        return 1
    return 0

def chi_co(a, b, t):
    if t >= a and t < b:
        return 1
    return 0

def chi_cc(a, b, t):
    if t >= a and t <= b:
        return 1
    return 0

def rotate(v, theta):
    c = math.cos(theta)
    s = math.sin(theta)
    return np.array([c*v[0]-s*v[1], s*v[0]+c*v[1]])

def deriv(f, a):
    return calculus.derivative(f, a)

def grad(f, a):
    a = list(a)
    grad = []
    for j in range(len(a)):
        def f_trace(x):
            b = a[:]
            b[j] = x
            return f(*b)
        grad.append(calculus.derivative(f_trace, a[j]))
    return np.array(grad)

def zip_lists(a, b):
    return list(zip(a, b))

def filter(df, a, b, value):
    mask = df[b] == value
    return df[a][mask]

def evaluate_bezier(controls, t):
    dim = len(controls[0])
    N = len(controls)
    controls = np.array(controls)
    sum = np.array([0.0] * dim)
    if N == 3:
        coefficients = [1,2,1]
    else:
        coefficients = [1,3,3,1]
    for j in range(N):
        sum += coefficients[j] * (1-t)**(N-j-1) * t**j * controls[j]
    return sum

def eulers_method(f, t0, y0, t1, N):
    h = (t1 - t0)/N
    if isinstance(y0, np.ndarray):
        points = [[t0, *y0]]
    else:
        points = [[t0, y0]]
    t = t0
    y = y0
    for _ in range(N):
        y += f(t, y) * h
        t += h
        if isinstance(y, np.ndarray):
            points.append([t, *y])
        else:
            points.append([t, y])
    return np.array(points)

# dirac delta function to be used in solving ODEs
def delta(t, a):
    breaks = un.retrieve('__breaks')
    if breaks is not None:
        breaks.append(a)
        return 0
    delta_on = un.retrieve('__delta_on')
    if np.isclose(t, a) and delta_on:
        return 1

    return 0

def line_intersection(lines):
    p1, p2 = [np.array(c) for c in lines[0]]
    q1, q2 = [np.array(c) for c in lines[1]]

    diff = p2-p1
    normal = [-diff[1], diff[0]]

    v = q2 - q1
    denom = dot(normal, v)
    if abs(denom) < 1e-10:
        bbox = diagram.bbox()
        return np.array([(bbox[0]+bbox[2])/2, (bbox[1]+bbox[3])/2])
    t = dot(normal, q1-p1) / denom
    return q1 - t*v

# line_line is another name for line_intersection, matching
# line_circle and circle_circle below.  It takes the two lines either
# separately, line_line(L1, L2), or as a pair, line_line((L1, L2))
def line_line(*lines):
    if len(lines) not in (1, 2):
        raise TypeError(f"line_line() takes 1 or 2 arguments, got {len(lines)}")
    if len(lines) == 1:
        lines = lines[0]
    return line_intersection(lines)

# Plane geometry.
#   A line is an array of two points on it, so it can be used directly
#     as the endpoints of a <line>.
#   A circle is (center, radius).
#   A triangle T is its three vertices (p, q, r).  Triangle functions work
#     at the first vertex p, so roll(T) moves on to the next vertex.  They
#     accept f(T) or f(p, q, r).
# Every name defined in this module is available to authors, so these
# functions avoid private helpers.

def perp_bisector(*args):
    # perpendicular bisector of the segment pq, given as perp_bisector(p, q)
    # or perp_bisector(L) with L = (p, q): from one unit on one side of pq
    # to one unit on the other, centered on the midpoint, so that
    # extent=(0.5-s, 0.5+s) on a <line> reaches s units each way
    if len(args) == 1:
        if np.array(args[0]).ndim != 2:
            raise TypeError("perp_bisector() expects a segment given by two points")
        p, q = args[0]
    elif len(args) == 2:
        p, q = args
    else:
        raise TypeError(f"perp_bisector() takes 1 or 2 arguments, got {len(args)}")
    p, q = np.array(p, dtype=float), np.array(q, dtype=float)
    m = midpoint(p, q)
    v = q - p
    n = normalize(np.array([-v[1], v[0]]))
    return np.array([m - n, m + n])

# perp_through and parallel_through take a point p and a line through
# q and r in any of these forms: f(p, (q, r)), f(p, q, r), or f(T) for a
# triangle T = (p, q, r)

def perp_through(*args):
    # line through p perpendicular to the line qr, from p to its foot on
    # qr (extended if needed); for a triangle this is the altitude from p
    if len(args) == 1:
        p, q, r = args[0]
    elif len(args) == 2:
        if np.array(args[1]).ndim != 2:
            raise TypeError("expected a point and a line given by two points")
        p, (q, r) = args
    elif len(args) == 3:
        p, q, r = args
    else:
        raise TypeError(f"perp_through() takes 1 to 3 arguments, got {len(args)}")
    p, q, r = [np.array(x, dtype=float) for x in (p, q, r)]
    f = foot((p, q, r))
    if distance(p, f) < 1e-10:
        # p is on the line qr: go one unit to one side instead
        v = r - q
        return np.array([p, p + normalize(np.array([-v[1], v[0]]))])
    return np.array([p, f])

def parallel_through(*args):
    # line through p parallel to the line qr: the same length and
    # direction as the segment qr, with p its midpoint
    if len(args) == 1:
        p, q, r = args[0]
    elif len(args) == 2:
        if np.array(args[1]).ndim != 2:
            raise TypeError("expected a point and a line given by two points")
        p, (q, r) = args
    elif len(args) == 3:
        p, q, r = args
    else:
        raise TypeError(f"parallel_through() takes 1 to 3 arguments, got {len(args)}")
    p, q, r = [np.array(x, dtype=float) for x in (p, q, r)]
    half = 0.5 * (r - q)
    return np.array([p - half, p + half])

def median(*T):
    # median from p: the segment from p to the midpoint of qr
    T = T[0] if len(T) == 1 else T
    p, q, r = [np.array(x, dtype=float) for x in T]
    return np.array([p, midpoint(q, r)])

def foot(*T):
    # foot of the perpendicular from p to the line qr
    T = T[0] if len(T) == 1 else T
    p, q, r = [np.array(x, dtype=float) for x in T]
    v = r - q
    return q + dot(p - q, v) / dot(v, v) * v

def altitude(*T):
    # altitude from p: the segment from p to its foot on the line qr
    T = T[0] if len(T) == 1 else T
    p = np.array(T[0], dtype=float)
    return np.array([p, foot(T)])

def angle_bisector(*T):
    # bisector of the angle at p: the segment from p to the side qr,
    # which it divides in the ratio |pq| : |pr|
    T = T[0] if len(T) == 1 else T
    p, q, r = [np.array(x, dtype=float) for x in T]
    a = distance(p, q)
    b = distance(p, r)
    return np.array([p, q + a / (a + b) * (r - q)])

def ex_angle_bisector(*T):
    # external bisector of the angle at p, perpendicular to angle_bisector
    T = T[0] if len(T) == 1 else T
    p, q, r = [np.array(x, dtype=float) for x in T]
    u = normalize(q - p)
    d = u - normalize(r - p)
    if length(d) < 1e-10:
        # q and r are on the same ray from p
        d = np.array([-u[1], u[0]])
    return np.array([p, p + normalize(d)])

def angle_n_sect(*args):
    # the n-1 lines from p that divide the angle at p into n equal angles,
    # each from p to where it meets the side qr, in order from pq to pr;
    # given as angle_n_sect(T, n) or angle_n_sect(p, q, r, n)
    if len(args) == 2:
        T, n = args
    elif len(args) == 4:
        T, n = args[:3], args[3]
    else:
        raise TypeError(f"angle_n_sect() takes 2 or 4 arguments, got {len(args)}")
    if n != int(n) or n < 1:
        raise ValueError(f"angle_n_sect() needs a positive integer n, got {n}")
    n = int(n)
    p, q, r = [np.array(x, dtype=float) for x in T]
    u, w, v = q - p, r - p, r - q
    # signed angle from pq to pr
    theta = math.atan2(u[0]*w[1] - u[1]*w[0], dot(u, w))
    result = []
    for k in range(1, n):
        d = rotate(u, k * theta / n)
        # where the ray p + t*d meets the line q + s*v
        s = ((p-q)[0]*d[1] - (p-q)[1]*d[0]) / (v[0]*d[1] - v[1]*d[0])
        result.append([p, q + s * v])
    return np.array(result).reshape(-1, 2, 2)

def centroid(*T):
    T = T[0] if len(T) == 1 else T
    p, q, r = [np.array(x, dtype=float) for x in T]
    return (p + q + r) / 3

def circumcenter(*T):
    T = T[0] if len(T) == 1 else T
    p, q, r = T
    return line_intersection((perp_bisector(p, q), perp_bisector(q, r)))

def orthocenter(*T):
    T = T[0] if len(T) == 1 else T
    p, q, r = T
    return line_intersection((perp_through((p, q, r)),
                              perp_through((q, r, p))))

def incenter(*T):
    T = T[0] if len(T) == 1 else T
    p, q, r = T
    return line_intersection((angle_bisector((p, q, r)),
                              angle_bisector((q, r, p))))

def excenter(*T):
    # center of the excircle opposite p, tangent to the side qr
    T = T[0] if len(T) == 1 else T
    p, q, r = T
    return line_intersection((angle_bisector((p, q, r)),
                              ex_angle_bisector((q, r, p))))

def inradius(*T):
    # distance from the incenter to a side, so that a circle with this
    # center and radius touches the sides
    T = T[0] if len(T) == 1 else T
    p, q, r = T
    return distance(incenter(T), (p, q))

def circumradius(*T):
    # distance from the circumcenter to a vertex
    T = T[0] if len(T) == 1 else T
    return distance(circumcenter(T), T[0])

def exradius(*T):
    # radius of the excircle opposite p: the distance from excenter(T)
    # to the side qr, which the excircle touches
    T = T[0] if len(T) == 1 else T
    p, q, r = T
    return distance(excenter(T), (q, r))

# circumcircle, incircle and excircle return a circle (center, radius),
# finding the center once and measuring the radius as circumradius,
# inradius and exradius do

def circumcircle(*T):
    T = T[0] if len(T) == 1 else T
    c = circumcenter(T)
    return [c, distance(c, T[0])]

def incircle(*T):
    T = T[0] if len(T) == 1 else T
    p, q, r = T
    c = incenter(T)
    return [c, distance(c, (p, q))]

def excircle(*T):
    # the excircle opposite p, which touches the side qr
    T = T[0] if len(T) == 1 else T
    p, q, r = T
    c = excenter(T)
    return [c, distance(c, (q, r))]

def line_circle(line, circle):
    # points where a line meets a circle, in order along the line
    # from its first point; empty if they don't meet
    p1, p2 = [np.array(x, dtype=float) for x in line]
    center = np.array(circle[0], dtype=float)
    radius = float(circle[1])
    v = p2 - p1
    w = p1 - center
    a = dot(v, v)
    b = 2 * dot(v, w)
    c = dot(w, w) - radius**2
    disc = b**2 - 4*a*c
    if abs(disc) <= 1e-10 * max(b**2, 4*abs(a*c), 1e-300):
        disc = 0  # tangent, up to rounding either way
    elif disc < 0:
        logger.warning("line_circle: the line and circle do not intersect")
        return np.empty((0, 2))
    s = math.sqrt(disc)
    t1 = (-b - s) / (2*a)
    t2 = (-b + s) / (2*a)
    return np.array([p1 + t1*v, p1 + t2*v])

def circle_circle(circle1, circle2):
    # points where two circles meet; empty if they don't meet.  Looking
    # from the first center toward the second, the right-hand point is first
    c1, r1 = np.array(circle1[0], dtype=float), float(circle1[1])
    c2, r2 = np.array(circle2[0], dtype=float), float(circle2[1])
    d = distance(c1, c2)
    if d < 1e-10:
        logger.warning("circle_circle: the circles are concentric")
        return np.empty((0, 2))
    u = (c2 - c1) / d
    n = np.array([-u[1], u[0]])
    x = (r1**2 - r2**2 + d**2) / (2*d)
    y_sq = r1**2 - x**2
    if abs(y_sq) <= 1e-10 * r1**2:
        y_sq = 0  # tangent, up to rounding either way
    elif y_sq < 0:
        logger.warning("circle_circle: the circles do not intersect")
        return np.empty((0, 2))
    y = math.sqrt(y_sq)
    base = c1 + x*u
    return np.array([base - y*n, base + y*n])

def solve(f, y, seed):
    return intersect(lambda x: f(x)-y, seed)

# find the intersection of two graphs or the zero of just one
def intersect(functions, seed=None, interval=None):
    bbox = diagram.bbox()
    width = bbox[2] - bbox[0]
    height = bbox[3] - bbox[1]
    tolerance = 1e-06 * height

    upper = bbox[3] + height
    lower = bbox[1] - height

    # we want to allow for some flexibility. We can find the intersection
    # of
    # -- two graphs f(x), g(x):  intersect((f,g), seed)
    # -- zero of f(x):           intersect(f, seed)
    # -- solve f(x) = y:         intersect((f, y), seed)
    # -- two lines:              intersect((p1,p2),(q1,q2),seed)
    if isinstance(functions, np.ndarray):
        if isinstance(functions[0], np.ndarray):
            return line_intersection(functions)
        try:
            y_value = float(functions[1])
            f = lambda x: functions[0](x) - y_value
        except:
            f = lambda x: functions[0](x) - functions[1](x)
    else:
        f = functions

    if interval is None:
        interval = (bbox[0], bbox[2])

    x0 = seed
    y0 = f(x0)

    if abs(y0) < tolerance:
        return x0

    dx = 0.002 * width
    x = x0
    x_left = -np.inf
    while x >= interval[0]:
        x -= dx
        try:
            y = f(x)
        except:
            break
        if y > upper or y < lower:
            break
        if abs(y) < tolerance:
            x_left = x
            break
        if y * y0 < 0:
            x_left = x
            break
    if x_left != -np.inf and abs(f(x_left) - f(x_left + dx)) > height:
        x_left = -np.inf

    x = x0
    x_right = np.inf
    while x <= interval[1]:
        x += dx
        try:
            y = f(x)
        except:
            break
        if y > upper or y < lower:
            break
        if abs(y) < tolerance:
            x_right = x
            break
        if y * y0 < 0:
            x_right = x
            break

    if x_right != np.inf and abs(f(x_right) - f(x_right - dx)) > height:
        x_right = np.inf

    if x_left < interval[0] and x_right > interval[1]:
        # we didn't find anything
        return x0

    if x_left < interval[0]:
        x2 = x_right
        x1 = x_right - dx

    if x_right > interval[1]:
        x2 = x_left + dx
        x1 = x_left

    if abs(x0 - x_right) < abs(x0 - x_left):
        x1 = x_right - dx
        x2 = x_right
    else:
        x1 = x_left
        x2 = x_left + dx

    for _ in range(8):
        mid = (x1 + x2) / 2
        if f(mid) * f(x1) < 0:
            x2 = mid
        else:
            x1 = mid
    return (x1+x2)/2

def proj_2d(*args):
    if len(args) == 1:
        p = args[0]
        if len(p) == 3:
            p = np.array([p[0],p[1],p[2],1])
    elif len(args) == 3:
        p = np.array([args[0], args[1], args[2], 1])
    elif len(args) == 4:
        p = np.array(args)
    else:
        logger.error("Error in proj_2d:  point must be three- or four-dimensional")
    return diagram.ctm().project_to_screen(p)

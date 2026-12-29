"""Briques de base : solides à partir de nappes, lofts, textes (manifold3d)."""
import numpy as np, manifold3d as m3
from matplotlib.textpath import TextPath
from matplotlib.font_manager import FontProperties
M = m3.Manifold; CS = m3.CrossSection; OP = m3.OpType

def maille(v, t):
    m = M(m3.Mesh(np.asarray(v, np.float32), np.asarray(t, np.uint32)))
    if m.status() != m3.Error.NoError: raise ValueError(m.status())
    return m if m.volume() > 0 else M(m3.Mesh(np.asarray(v, np.float32), np.asarray(t, np.uint32)[:, ::-1].copy()))
def boite(x0, x1, y0, y1, z0, z1): return M.cube((x1-x0, y1-y0, z1-z0)).translate((x0, y0, z0))
def cyl(p0, p1, r, r2=None, n=48):
    p0, p1 = np.array(p0, float), np.array(p1, float); d = p1-p0; L = np.linalg.norm(d); d /= L
    a = np.array([0, 0, 1.]) if abs(d[2]) < .9 else np.array([1., 0, 0]); u = np.cross(a, d); u /= np.linalg.norm(u); v = np.cross(d, u)
    T = np.column_stack([u, v, d, p0]); return M.cylinder(L, r, r if r2 is None else r2, n).transform(T)
def union(l): return M.batch_boolean([x for x in l if x is not None], OP.Add)
def hull(l): return M.batch_hull(l)
def loft(S):
    """S : sections (k, n, 3), boucles fermées de même nombre de points, étoilées autour de leur centre."""
    S = np.asarray(S, float); k, n, _ = S.shape; v = S.reshape(-1, 3); t = []
    for i in range(k-1):
        a = i*n+np.arange(n); b = i*n+(np.arange(n)+1) % n
        t += [np.column_stack([a, b, b+n]), np.column_stack([a, b+n, a+n])]
    c0, c1 = len(v), len(v)+1; v = np.vstack([v, S[0].mean(0), S[-1].mean(0)]); a = np.arange(n); b = (a+1) % n
    t += [np.column_stack([b, a, 0*a+c0]), np.column_stack([a+(k-1)*n, b+(k-1)*n, 0*a+c1])]
    return maille(v, np.vstack(t))
def nappe(X, Y, Zb, Zh):
    """Solide entre deux surfaces z sur une grille (i, j)."""
    n, m = X.shape; g = lambda Z: np.stack([X, Y, Z], -1).reshape(-1, 3); v = np.vstack([g(Zb), g(Zh)]); N = n*m
    I = np.arange(N).reshape(n, m); a, b, c, d = I[:-1, :-1].ravel(), I[1:, :-1].ravel(), I[1:, 1:].ravel(), I[:-1, 1:].ravel()
    t = [np.column_stack([a+N, b+N, c+N]), np.column_stack([a+N, c+N, d+N]), np.column_stack([a, c, b]), np.column_stack([a, d, c])]
    bord = np.concatenate([I[:, 0], I[-1, 1:], I[:-1, -1][::-1], I[0, 1:-1][::-1]]); p, q = bord, np.roll(bord, -1)
    t += [np.column_stack([p, q, q+N]), np.column_stack([p, q+N, p+N])]
    return maille(v, np.vstack(t))
def couronne(prof, n=144):
    """Anneau : prof(theta) -> boucle (r, z)."""
    th = np.linspace(0, 2*np.pi, n, endpoint=False); P = np.array([prof(t) for t in th]); m = P.shape[1]
    v = np.stack([P[..., 0]*np.cos(th)[:, None], P[..., 0]*np.sin(th)[:, None], P[..., 1]], -1).reshape(-1, 3); t = []
    for i in range(n):
        a = i*m+np.arange(m); b = i*m+(np.arange(m)+1) % m; j = (i+1) % n; c = j*m+np.arange(m); d = j*m+(np.arange(m)+1) % m
        t += [np.column_stack([a, b, d]), np.column_stack([a, d, c])]
    return maille(v, np.vstack(t))
_police = FontProperties(family='DejaVu Sans', weight='bold')
def texte(s, h, ep):
    """Texte centré dans le plan xy, hauteur h, extrudé sur ep vers +z."""
    p = TextPath((0, 0), s, size=h/.73, prop=_police).to_polygons(); cs = CS.even_odd([np.asarray(q[:-1]) for q in p if len(q) > 3])
    b = cs.bounds(); return cs.translate((-(b[0]+b[2])/2, -(b[1]+b[3])/2)).extrude(ep)
def pose(m, o, u, v):
    """Place un solide du plan (x, y, z) sur l'origine o, axes u, v (normale = u x v)."""
    u, v = np.array(u, float), np.array(v, float); return m.transform(np.column_stack([u, v, np.cross(u, v), np.array(o, float)]))
def tri(m):
    q = m.to_mesh(); return np.asarray(q.vert_properties)[:, :3], np.asarray(q.tri_verts)

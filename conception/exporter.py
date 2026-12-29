"""Oriente chaque pièce pour l'impression, la numérote, contrôle qu'elle tient sur la P2S et écrit les STL."""
import os, sys, numpy as np, trimesh, shapely, shapely.geometry as sg, avion_cao as A, forme as F
from solide import *
from cassette import *
PLATEAU = 250.0       # P2S : 256 mm, on garde 3 mm de marge tout autour
def R(*lignes): return np.array(lignes, float)
XH = R([0, 1, 0], [0, 0, 1], [1, 0, 0]); XB = R([0, 0, 1], [0, 1, 0], [-1, 0, 0])      # x vers le haut / vers le bas
YH = R([0, 0, 1], [1, 0, 0], [0, 1, 0]); YB = R([1, 0, 0], [0, 0, 1], [0, -1, 0]); ZH = np.eye(3); ZB = R([1, 0, 0], [0, -1, 0], [0, 0, -1])
def orientation(k):
    if k in ('fuselage_avant',): return XB
    if k in ('fuselage_arriere', 'bloc_moteur', 'trappe_arriere') or 'barre' in k or 'bras' in k: return XH
    if k == 'trappe_avant': return XB
    if k in ('D3', 'D4'): return YB
    if k[0] == 'D' and k[1:].isdigit() or k in ('elevon', 'guignol'): return YH
    if 'bague_bas' in k or k == 'platine': return ZB
    if k.startswith('derive'):
        a = [float(F.z_surface(x, A.DER['y'])[1]) for x in (A.DER['x0'], A.DER['x1'])]; p = np.arctan2(a[1]-a[0], A.DER['x1']-A.DER['x0']); c, s = np.cos(p), np.sin(p); return R([c, 0, s], [0, 1, 0], [-s, 0, c])
    if k[3:4] in ('H', 'B') and k[2:3] == '_': return (YB if (k[4] == '1') == (k[3] == 'H') else YH) if k[3] == 'H' else (YH if k[4] == '1' else YB)
    return ZH
def tourner(m, r, t=(0, 0, 0)): return m.transform(np.column_stack([r, np.array(t, float)]))
def poser(m):
    b = m.bounding_box(); m = m.translate((0, 0, -b[2])); v = tri(m)[0][:, :2]; h = trimesh.convex.hull_points(v) if False else np.asarray(sg.MultiPoint(v).convex_hull.exterior.coords)
    best = min(np.arange(0, 180, 1.5), key=lambda a: max(np.ptp(h @ np.array([[np.cos(np.radians(a)), np.sin(np.radians(a))], [-np.sin(np.radians(a)), np.cos(np.radians(a))]]), axis=0).tolist())+(0 if a == 0 else .5))
    m = m.rotate((0, 0, best)); b = m.bounding_box(); return m.translate((-(b[0]+b[3])/2, -(b[1]+b[4])/2, 0)), best
def repere(m, txt):
    """Grave le numéro (0,6 mm) dans la face posée sur le plateau."""
    P = [p for p in m.slice(.3).to_polygons()]
    if not P: return m
    g = max([q for q in [shapely.Polygon(p).buffer(0) for p in P] if not q.is_empty], key=lambda q: q.area)
    for p in P:
        q = shapely.Polygon(p).buffer(0)
        if q.area < g.area-1e-6 and g.contains(q.representative_point()): g = g.difference(q)
    if g.geom_type != 'Polygon': g = max(g.geoms, key=lambda q: q.area)
    c = shapely.maximum_inscribed_circle(g); (x, y), (x2, y2) = c.coords; r = np.hypot(x2-x, y2-y)
    h = min(12., r*1.1)
    if h < 3: return m
    for a in np.arange(0, 180, 15):
        t = texte(txt, h, .6).mirror((1, 0, 0)).rotate((0, 0, float(a))).translate((x, y, 0)); b = t.project()
        if (b-CS([np.asarray(g.exterior.coords[:-1])])).area() < .5: return m-t
    return m
def etiquette(c, l, txt, miroir):
    """Numéro en relief (0,4 mm) sur la face intérieure d'une lamelle."""
    f = l['f']; v = l['vh']+f*8.6; t = texte(txt, 5, 120)
    if (f > 0) != miroir: t = t.mirror((1, 0, 0))
    t = t.translate((-1 if abs(v) < 50 else 0, v, -60)); zp = c.zh if f > 0 else c.zb
    X, Y = np.meshgrid(np.linspace(-24, 24, 25), np.linspace(v-5, v+5, 5), indexing='ij'); z = zp(X, Y); e = EP_LAM
    return (t ^ (nappe(X, Y, z-e-.4, z-e+.4) if f > 0 else nappe(X, Y, z+e-.4, z+e+.4)))
def controle(m, nom):
    v, t = tri(m); T = trimesh.Trimesh(v, t); b = np.ptp(v, axis=0); n = T.face_normals; z = v[t].min(1)[:, 2]
    sp = T.area_faces[(n[:, 2] < -.77) & (z > .5)].sum()/100; ap = T.area_faces[(n[:, 2] < -.99) & (z < .05)].sum()/100
    return dict(nom=nom, tient=bool((b <= PLATEAU+.01).all()), etanche=bool(T.is_watertight), corps=len(m.decompose()), dim=b.round().astype(int).tolist(), surplomb=round(float(sp), 1), appui=round(float(ap), 1))
def main(out):
    P, cs, tr = A.pieces(); B = []
    def ecrire(m, nom, rep=''):
        os.makedirs(os.path.join(out, rep), exist_ok=True); m = union([c for c in m.simplify(.01).decompose() if c.volume() > 1.]); v, t = tri(m); trimesh.Trimesh(v, t, process=False).export(os.path.join(out, rep, nom+'.stl')); B.append(controle(m, nom))
    for k, m in P.items():
        if k[:2] in ('AV', 'AR') and k[2] == '_' and 'bague' not in k: continue
        if k in ('guignol', 'derive_g') or k.split('_')[0] in ('jambe', 'semelle', 'berceau', 'biellette'): continue
        mat = 'ASA' if 'bague_bas' in k or k in ('bloc_moteur', 'platine') else 'LW-ASA'; r = orientation(k)
        if k.startswith(('fuselage', 'trappe', 'bloc', 'platine')): ecrire(poser(tourner(m, r))[0], k, '1-'+mat if mat == 'LW-ASA' else '2-'+mat); continue
        for s, c in ((1, 'D'), (-1, 'G')):
            q = m if s > 0 else (P['derive_g'] if k == 'derive' else m).mirror((0, 1, 0)); rr = r if s > 0 else r @ np.diag([1, -1, 1]) if r[2, 1] else r
            if s < 0 and r[2, 1]: rr = (np.diag([1, -1, 1]) @ r) if False else R(-r[0], r[1], r[2]) @ np.diag([1, -1, 1])
            nom = c+k[1:] if k[0] == 'D' and k[1:].isdigit() else k+'_'+c; o, _ = poser(tourner(q, rr)); ecrire(repere(o, nom.replace('_bague', '').replace('elevon', 'EL').replace('_haut', ' H').replace('_bas', ' B').replace('derive', 'DV').replace('_', '')), nom, '1-LW-ASA' if mat == 'LW-ASA' else '2-ASA')
    for n, c in cs.items():                                         # un plateau de 12 lamelles par cassette
        for s, cote in ((1, 'D'), (-1, 'G')):
            L = []; y = 0
            for l in c.lam:
                k = f"{n}_{'H' if l['f'] > 0 else 'B'}{l['i']+1}"; m = max((l['m']+etiquette(c, l, f"{n}{cote} {k[3:]}", s < 0)).decompose(), key=lambda q: q.volume())
                if s < 0: m = m.mirror((0, 1, 0))
                r = orientation(k); r = R(-r[0], r[1], r[2]) @ np.diag([1, -1, 1]) if s < 0 else r
                o = tourner(m, r); v = tri(o)[0]; ax = np.ptp(v, axis=0)
                if ax[0] < ax[1]: o = o.rotate((0, 0, 90))
                b = o.bounding_box(); o = o.translate((-(b[0]+b[3])/2, y-b[1], -b[2])); y += b[4]-b[1]+3; L.append(o)
            m = union(L); b = m.bounding_box(); ecrire(m.translate((0, -(b[1]+b[4])/2, 0)), f'volets_{n}{cote}_x12', '1-LW-ASA')
    pet = []; x = y = 0.; hl = 0
    for k in ['AV_barre_H', 'AV_barre_B', 'AR_barre_H', 'AR_barre_B']+['AV_bras', 'AR_bras', 'guignol']:
        for j in range(2):
            q = P[k] if j == 0 else P[k].mirror((0, 1, 0)); o = tourner(q, orientation(k)); v = tri(o)[0]; b = np.ptp(v, axis=0)
            if b[1] > b[0]: o = o.rotate((0, 0, 90))
            b = o.bounding_box()
            if x+b[3]-b[0] > 235: x = 0; y += hl+6; hl = 0
            pet.append(o.translate((x-b[0], y-b[1], -b[2]))); x += b[3]-b[0]+6; hl = max(hl, b[4]-b[1])
    m = union(pet); b = m.bounding_box(); ecrire(m.translate((-(b[0]+b[3])/2, -(b[1]+b[4])/2, 0)), 'petites_pieces_x%d' % len(pet), '3-PETG')
    # train : lames et biellettes couchées sur leur flanc (couches dans le sens de l'effort), berceaux à l'envers
    def rang(L, ecart=5):
        x, R_ = 0., []
        for o in L:
            v = tri(o)[0]; b = np.ptp(v, axis=0); o = o.rotate((0, 0, 90)) if b[0] > b[1] else o; b = o.bounding_box(); R_.append(o.translate((x-b[0], -(b[1]+b[4])/2, -b[2]))); x += b[3]-b[0]+ecart
        m = union(R_); b = m.bounding_box(); return m.translate((-(b[0]+b[3])/2, 0, 0))
    G = [(tr['nez'], 1), (tr['aile'], 1), (tr['aile'], -1)]
    # repère local (u, t, w) -> plateau ; le nez est en miroir (repère indirect)
    def sur_flanc(j, m, s): q = m.mirror((1, 0, 0)) if (j.nez or s < 0) else m; return q.transform(np.column_stack([np.array([[1, 0, 0], [0, 0, -1], [0, 1, 0]], float), np.zeros(3)]))
    ecrire(rang([sur_flanc(j, m, s) for j, s in G for m in (j.lame, j.bras)]), 'train_jambes_x6', '3-PETG')
    ecrire(rang([(j.berceau.mirror((1, 0, 0)) if (j.nez or s < 0) else j.berceau).rotate((180, 0, 0)) for j, s in G]), 'train_berceaux_x3', '3-PETG')
    ecrire(rang([sur_flanc(j, j.semelle, s) for j, s in G]), 'semelles_x3', '4-TPU')
    for q in B: print('%-20s %s %-14s corps %2d  surplomb %5.1f cm2  appui %5.1f cm2%s' % (q['nom'], 'OK ' if q['tient'] else 'TROP GRAND', q['dim'], q['corps'], q['surplomb'], q['appui'], '' if q['etanche'] else '  NON ETANCHE'))
if __name__ == '__main__': main(sys.argv[1])

"""Miniature d'exposition noir et blanc (1/5,2, 24 cm d'envergure), pièces emboîtées, sans support.
Usage : python miniature.py dossier_sortie apercu.pkl"""
import sys, os, pickle, numpy as np, forme as F
F.E_BF = 6.6                                              # bord de fuite épaissi, sinon il ne s'imprime pas à cette taille
import avion_cao as A
from solide import *
K = 1/5.2; J = .12; JR = m3.JoinType.Round               # échelle ; jeu par côté (mm)
def redresse(P):
    """Annule le vrillage : bord d'attaque et bord de fuite tombent dans le plan z = 0, où l'on coupe l'aile en deux."""
    P = np.asarray(P, float).copy(); y = P[:, 1]; c = F.corde(y); x0 = F.x_ba(y); s = np.clip((P[:, 0]-x0)/c, 0, 1); t = -np.tan(np.radians(F.vrillage(y)))*c; P[:, 2] -= t*(s-.25); return P
def mini(m): v, t = tri(m); return maille(redresse(v)*K, t)
ext = A.voilure(-A.Y0, A.Y0, True); aile = A.voilure(A.Y0-.5, F.DEMI_ENV); pod = [(x, r, z) for x, r, z in zip(np.linspace(A.X_FR, F.X_CLOISON, 12), np.interp(np.linspace(A.X_FR, F.X_CLOISON, 12), [A.X_FR, 500, F.X_CLOISON], [22, 21, 19.5]), np.interp(np.linspace(A.X_FR, F.X_CLOISON, 12), [A.X_FR, 500, F.X_CLOISON], [16, 21, F.Z_PROP]))]
th = np.linspace(0, 2*np.pi, 64, endpoint=False); nac = hull([loft([np.column_stack([0*th+x, r*np.cos(th), z+r*np.sin(th)]) for x, r, z in pod])]+[boite(500, 571.5, -14, 14, 0, 4)])
corps = union([mini(ext), mini(aile), mini(aile.mirror((0, 1, 0))), nac.scale((K, K, K))]); G = 200
haut0, bas0 = corps ^ boite(-G, G, -G, G, 0, G), corps ^ boite(-G, G, -G, G, -G, 0)
def cote(m, x, y, dessus=True):
    """Hauteur de la peau au point (x, y)."""
    b = (m ^ boite(x-.05, x+.05, y-.05, y+.05, -G, G)).bounding_box(); return b[5] if dessus else b[2]
trou_h, trou_b, plus_b, capots, ouverts, H, N = [], [], [], {}, {}, {}, 0
V = {'1': (F.X_AV, 1), '2': (F.X_AV, -1), '3': (F.X_AR, 1), '4': (F.X_AR, -1)}; R = F.R_TROU*K
for n, (x, s) in V.items():
    x, y = x*K, s*F.Y_VENT*K; anneau = haut0 ^ (cyl((x, y, 0), (x, y, 60), R+.6, n=120)-cyl((x, y, -1), (x, y, 61), R, n=120)); v = tri(haut0 ^ cyl((x, y, 1), (x, y, 60), R, n=90))[0]; zmin = min(cote(haut0, x+(R-.2)*np.cos(a), y+(R-.2)*np.sin(a)) for a in np.linspace(0, 2*np.pi, 24)); zc = np.floor((zmin-1.6)/.12)*.12; H[n] = zc
    cle = lambda j: boite(x+R-1.2, x+R+1.0+j, y-1-j, y+1+j, zc, 60); trou_h += [cyl((x, y, zc), (x, y, 60), R, n=120), cyl((x, y, -1), (x, y, zc+1), R-1.1, n=120), cle(J)]
    c = haut0 ^ (cyl((x, y, zc), (x, y, 60), R-J, n=120)+cle(-.05)); peau = haut0.translate((0, 0, -.45)); lignes = union([boite(x-R, x+R, y+q*R/3-.25, y+q*R/3+.25, 0, 60) for q in range(-2, 3)])
    pts = union([cyl((x-1.5*(int(n)-1)+3*k, y, zc-1), (x-1.5*(int(n)-1)+3*k, y, zc+.4), .8, n=20) for k in range(int(n))]); capots['volets_fermes_'+n] = c-(lignes-peau)-pts
    an = (haut0 ^ (cyl((x, y, zc), (x, y, 60), R-J, n=120)+cle(-.05)))-cyl((x, y, 0), (x, y, 60), R-1.5, n=120); lam = []
    for q in range(-2, 3): vq = q*R/3; w = np.sqrt((R-.8)**2-vq**2); zt = cote(haut0, x, y+vq); lam.append(hull([boite(x-w, x+w, y+vq-.5, y+vq+.5, zc, zc+1), boite(x-w*.9, x+w*.9, y+vq-.5+s*1., y+vq+.5+s*1., zt+2.6, zt+3.4)]))
    ouverts['volets_ouverts_'+n] = an+union(lam)-pts
    # ventre : trou, trois bras et un moyeu, comme le support moteur
    trou_b.append(cyl((x, y, -60), (x, y, 1), R-1.1, n=120)); bras = union([boite(0, R, -.9, .9, -2.4, 0).rotate((0, 0, a)) for a in (0, 120, 240)]+[cyl((0, 0, -3), (0, 0, 0), 3.4, n=48)]); plus_b.append((bras-cyl((0, 0, -4), (0, 0, 1), 1.65, n=32)).translate((x, y, 0)))
# goupilles d'assemblage des deux moitiés
GP = [(-5, 0), (430, 0), (255, 235), (255, -235), (330, 350), (330, -350)]; prof = {}
for x, y in GP:
    x, y = x*K, y*K; ph = min(3.2, min(cote(haut0, x+a, y+b) for a in (-2, 2) for b in (-2, 2))-.9); pb = min(3.2, -max(cote(bas0, x+a, y+b, False) for a in (-2, 2) for b in (-2, 2))-.9); prof[(x, y)] = (ph, pb); trou_h.append(cyl((x, y, -1), (x, y, ph), 2.0+J, n=40)); trou_b.append(cyl((x, y, -pb), (x, y, 1), 2.0+J, n=40))
# verrière noire
vis = CS([[(-4, -15), (12, -23), (40, -20), (45, 0), (40, 20), (12, 23), (-4, 15), (-8, 0)]]).offset(3, JR); vp = lambda j: vis.scale((K, K)).offset(j, JR).extrude(60); v = tri(haut0 ^ vp(0).translate((0, 0, 1)))[0]; zv = np.floor((min(cote(haut0, px*K, py*K) for q in vis.to_polygons() for px, py in q)-1.3)/.12)*.12; trou_h.append(vp(0).translate((0, 0, zv))); verriere = haut0 ^ vp(-J).translate((0, 0, zv))
# traits des élevons
def trait(p, q, w=.28): d = np.array(q)-p; d = d/np.hypot(*d); n = np.array([-d[1], d[0]])*w; return CS([[tuple(p-n), tuple(q-n), tuple(q+n), tuple(p+n)]]).extrude(60)
hx = lambda y: float(A.x_charniere(y))*K; e0, e1 = 352*K, 600*K; L = union([trait(np.array([hx(352), e0]), np.array([hx(600), e1])), trait(np.array([hx(352), e0]), np.array([130, e0])), trait(np.array([hx(600), e1]), np.array([130, e1]))]); L = L+L.mirror((0, 1, 0)); trou_h.append(L-haut0.translate((0, 0, -.35)))
# dérives : une plaque biseautée et son tenon, la même pièce des deux côtés
D = A.DER; ha = D['h']*K; r0, r1 = D['x0']*K, D['x1']*K; ch = r1-r0; plan = CS([[(0, 0), (ch, 0), (D['bx']*K+D['ct']*K, ha), (D['bx']*K, ha)]]).offset(-1.2, JR).offset(1.2, JR); der = hull([plan.extrude(1.2).translate((0, 0, .4)), plan.offset(-.6, JR).extrude(2.0)])
TX, TL, TP = 3.2, 13., 3.4; tenon = boite(TX, TX+TL, -TP, 2, 0, 2.0); der = der+tenon; ys = D['y']*K; ca = np.radians(D['cant']); zpied = cote(haut0, r0+TX+TL/2, ys)
def pose_der(m, s): return pose(m, (r0, s*(ys-np.cos(ca)), zpied-.35), (1, 0, 0), (0, s*np.sin(ca), np.cos(ca))) if s > 0 else pose(m, (r0, ys-np.cos(ca), zpied-.35), (1, 0, 0), (0, np.sin(ca), np.cos(ca))).mirror((0, 1, 0))
f = boite(TX-J, TX+TL+J, -TP-.25, 6, -J, 2.0+J)+plan.offset(J, JR).extrude(2.0+2*J).translate((0, 0, -J))
for s in (1, -1): q = pose_der(f, s); trou_h.append(q); trou_b.append(q)
# pieds
ZS = -19.; PI = {'avant': (104*K, 0., 1), 'droit': (494*K, 213*K, 0), 'gauche': (494*K, -213*K, 0)}; LG = {}
for n, (x, y, av) in PI.items():
    zb = cote(bas0, x, y, False); fond = min(zb-1.2, -5.6); plus_b.append(hull([bt.translate((x, y, 0)) for bt in (boite(-5.2, 5.2, -3.6, 3.6, -1.0, 0), boite(-3.8, 3.8, -2.6, 2.6, fond, -1))])); trou_b.append(boite(x-1.8-J, x+1.8+J, y-1.3-J, y+1.3+J, -G, fond+4.8)); LG[n] = (x, y, fond)
def pied(fond):                                           # couché : profil dans le plan (x, z), épaisseur 2,6
    h = fond-ZS; c = CS([[(-1.8, 4.6), (1.8, 4.6), (1.8, 0), (1.5, -h+1.6), (3.0, -h), (-3.0, -h), (-1.5, -h+1.6), (-1.8, 0)][::-1]]); return (c+CS([[(-2.6, 0), (2.6, 0), (2.0, -1.6), (-2.0, -1.6)][::-1]])).extrude(2.6)
# hélices : pales plates à dos bombé, moyeu et pivot vers le haut
def tripale(R_, large, ep, moyeu, h, pivot, hp):
    s = np.linspace(0, 1, 20); w = large*np.interp(s, [0, .2, .45, .8, 1], [.55, .85, 1, .72, .30]); a = np.radians(np.interp(s, [0, 1], [8, -8])); r = moyeu*.6+(R_-moyeu*.6)*s
    P = [(q*np.cos(t)-e*np.sin(t), q*np.sin(t)+e*np.cos(t)) for q, t, e in zip(r, a, w*.62)]+[(q*np.cos(t)+e*np.sin(t), q*np.sin(t)-e*np.cos(t)) for q, t, e in list(zip(r, a, w*.38))[::-1]]; pale = CS([P]) if CS([P]).area() > 0 else CS([P[::-1]]); pale = pale.offset(-.3, JR).offset(.3, JR).extrude(ep)
    return union([pale.rotate((0, 0, 120*k)) for k in range(3)]+[cyl((0, 0, 0), (0, 0, .5), moyeu-.5, moyeu, n=48), cyl((0, 0, .5), (0, 0, h), moyeu, n=48), cyl((0, 0, h), (0, 0, h+hp-.4), pivot, n=32), cyl((0, 0, h+hp-.4), (0, 0, h+hp), pivot, pivot-.4, n=32)])
helice = tripale(11.3, 3.6, 1.2, 2.4, 1.8, 1.4, 2.6); helice_ar = tripale(F.R_PROP*K, 4.8, 1.4, 2.7, 6.6, 1.4, 6.); xp = F.X_CLOISON*K; zp = F.Z_PROP*K; trou_h.append(cyl((xp-7.5, 0, zp), (xp+2, 0, zp), 1.65, n=32))
gou = lambda l: hull([cyl((0, 0, .4), (0, 0, l-.4), 2.0, n=40), cyl((0, 0, 0), (0, 0, l), 1.6, n=40)])
haut = haut0-union(trou_h); bas = union([bas0-union(trou_b[:4])]+plus_b)-union(trou_b[4:]); mx = lambda m: max(m.decompose(), key=lambda q: q.volume()); haut, bas = mx(haut), mx(bas)
pos0 = lambda m: (lambda b: m.translate((-(b[0]+b[3])/2, -(b[1]+b[4])/2, -b[2])))(m.bounding_box())
lg = sorted({round(a+b-.4, 1) for a, b in prof.values()}); BL = {'dessus': haut, 'derive_x2': der}; NO = {'ventre': bas.rotate((180, 0, 0)), 'verriere': verriere, **capots, **ouverts, 'helice_arriere': helice_ar, 'pied_avant': pied(LG['avant'][2]), 'pied_arriere_x2': pied(LG['droit'][2])}; BL['helice_x4'] = helice
gp = {}
for (a, b) in prof.values(): l = round(a+b-.4, 1); gp[l] = gp.get(l, 0)+1
for l, k in gp.items(): NO[f'goupille_{l}mm_x{k}'.replace('.', '-')] = gou(l)
out = sys.argv[1]; import trimesh
for c, d in (('blanc', BL), ('noir', NO)):
    os.makedirs(f'{out}/{c}', exist_ok=True)
    for k, m in d.items():
        m = pos0(m).simplify(.004); v, t = tri(m); tm = trimesh.Trimesh(v, t); tm.export(f'{out}/{c}/{k}.stl'); b = m.bounding_box(); print(f'{c:6s}{k:22s} {b[3]-b[0]:6.1f} {b[4]-b[1]:6.1f} {b[5]-b[2]:5.1f} mm  {m.volume()/1000:5.1f} cm3  corps {len(m.decompose())} étanche {tm.is_watertight}')
print('goupilles', prof, 'pieds', LG, 'capots z', H, 'verrière z', zv)
# montage : pour l'aperçu et le contrôle des collisions
M_ = {'dessus': (haut, 'b'), 'ventre': (bas, 'n'), 'verriere': (verriere, 'n'), 'derive_D': (pose_der(der, 1), 'b'), 'derive_G': (pose_der(der, -1), 'b'), 'helice_arriere': (helice_ar.rotate((0, -90, 0)).translate((xp+6.8, 0, zp)), 'n')}
for n, (x, s) in V.items(): M_['fermes_'+n] = (capots['volets_fermes_'+n], 'n'); M_['ouverts_'+n] = (ouverts['volets_ouverts_'+n], 'n'); M_['helice_'+n] = (helice.rotate((180, 0, 20*int(n))).translate((x*K, s*F.Y_VENT*K, 2.0)), 'b')
for n, (x, y, fo) in LG.items(): M_['pied_'+n] = (pied(fo).translate((0, 0, -1.3)).rotate((90, 0, 0)).translate((x, y, fo)), 'n')
for (x, y), (a, b) in prof.items(): M_[f'goupille_{x:.0f}_{y:.0f}'] = (gou(round(a+b-.4, 1)).translate((x, y, -b+.2)), 'n')
import itertools
for (a, (p, _)), (b, (q, _)) in itertools.combinations(M_.items(), 2):
    if {a[:3], b[:3]} == {'fer', 'ouv'}: continue
    w = (p ^ q).volume()
    if w > .02: print('COLLISION', a, b, round(w, 2), 'mm3')
pickle.dump({k: (*tri(m), c) for k, (m, c) in M_.items()}, open(sys.argv[2], 'wb'))

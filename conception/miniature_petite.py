"""Petite miniature toute blanche (1/9, 14 cm), un seul plateau, sans support. Usage : python miniature_petite.py dossier apercu.pkl"""
import sys, os, pickle, itertools, numpy as np, forme as F
K = 1/9; F.E_BF = 1.3/K
import avion_cao as A, trimesh
from solide import *
J = .12; JR = m3.JoinType.Round; G = 200
def poly(P): P = np.array(P); x, y = P.T; return CS([(P if x@np.roll(y, -1)-y@np.roll(x, -1) > 0 else P[::-1]).tolist()])
def mini(m):
    v, t = tri(m); P = np.asarray(v, float).copy(); y = P[:, 1]; c = F.corde(y); s = np.clip((P[:, 0]-F.x_ba(y))/c, 0, 1); P[:, 2] += np.tan(np.radians(F.vrillage(y)))*c*(s-.25); return maille(P*K, t)
th = np.linspace(0, 2*np.pi, 48, endpoint=False); X = np.linspace(A.X_FR, F.X_CLOISON, 12); nac = hull([loft([np.column_stack([0*th+x, r*np.cos(th), z+r*np.sin(th)]) for x, r, z in zip(X, np.interp(X, [A.X_FR, 500, F.X_CLOISON], [23, 23, 23]), np.interp(X, [A.X_FR, 500, F.X_CLOISON], [16, 21, 26]))]), boite(500, 571.5, -14, 14, 0, 4)])
aile = A.voilure(A.Y0-.5, F.DEMI_ENV); corps = union([mini(A.voilure(-A.Y0, A.Y0, True)), mini(aile), mini(aile.mirror((0, 1, 0))), nac.scale((K, K, K))]); H0, B0 = corps ^ boite(-G, G, -G, G, 0, G), corps ^ boite(-G, G, -G, G, -G, 0)
def cote(m, x, y, d=True): b = (m ^ boite(x-.05, x+.05, y-.05, y+.05, -G, G)).bounding_box(); return b[5] if d else b[2]
th_, pH, tb, pB = [], [], [], []; R = F.R_TROU*K; creux = H0-H0.translate((0, 0, -.45))      # creux : pellicule de 0,45 mm sous la peau, pour graver
for x, y, s in [(x*K, s*F.Y_VENT*K, s) for x in (F.X_AV, F.X_AR) for s in (1, -1)]:
    th_.append(cyl((x, y, -1), (x, y, 60), R-.5, n=96)); pH.append((cyl((x, y, 0), (x, y, 60), R+.1, n=96)-cyl((x, y, -1), (x, y, 61), R-1.0, n=96)) ^ H0.translate((0, 0, .45)))
    for q in (-1.5, -.5, .5, 1.5):                       # lamelles ouvertes : lames debout, posées sur le plateau
        vq = q*R*.43; w = np.sqrt((R-.45)**2-vq**2); zt = min(cote(H0, x+a*w*.8, y+vq) for a in (-1, 0, 1)); pH.append(hull([boite(x-w, x+w, y+vq-.45, y+vq+.45, 0, zt), boite(x-w*.86, x+w*.86, y+vq-.45, y+vq+.45, 0, zt+1.7)]))
    tb.append(cyl((x, y, -60), (x, y, 1), R-.5, n=96)); a = np.radians(np.linspace(8, -14, 12)); r = np.linspace(1.4, R, 12); w = 2.5*np.interp(np.linspace(0, 1, 12), [0, .4, 1], [.6, 1, .5])      # l'hélice, vue de dessous : ses 3 pales la portent
    c = poly([(q*np.cos(t)-e*np.sin(t)*.5, q*np.sin(t)+e*np.cos(t)*.5) for q, t, e in zip(r, a, w)][::-1]+[(q*np.cos(t)+e*np.sin(t)*.5, q*np.sin(t)-e*np.cos(t)*.5) for q, t, e in zip(r, a, w)])
    pB += [c.extrude(1.2).rotate((0, 0, 120*k)).translate((x, y, -1.2)) for k in range(3)]+[cyl((x, y, -2.8), (x, y, 0), 1.2, 1.7, n=32)]
for x, y in ((-10, 0), (430, 0), (255, 235), (255, -235)):
    x, y = x*K, y*K; a = min(2.4, cote(H0, x, y)-.8); b = min(2.4, -cote(B0, x, y, False)-.8); th_.append(cyl((x, y, -1), (x, y, a), 1.5+J, n=32)); tb.append(cyl((x, y, -b), (x, y, 1), 1.5+J, n=32)); print('goupille', round(x), round(y), round(a+b, 2))
hx = lambda y: float(A.x_charniere(y))*K
def trait(p, q, w=.24): p, q = np.array(p), np.array(q); d = (q-p)/np.hypot(*(q-p)); n = np.array([-d[1], d[0]])*w; m = CS([[tuple(p-n), tuple(q-n), tuple(q+n), tuple(p+n)]]).extrude(60); return m+m.mirror((0, 1, 0))
L = [trait((hx(352), 352*K), (hx(600), 600*K)), trait((hx(352), 352*K), (80, 352*K)), trait((hx(600), 600*K), (80, 600*K))]+[trait((x*K, 0), (x*K, 35*K)) for x in (60, 183, 398)]+[trait((60*K, 35*K), (398*K, 35*K))]
vis = CS([[(-4, -15), (12, -23), (40, -20), (45, 0), (40, 20), (12, 23), (-4, 15), (-8, 0)]]).offset(3, JR).scale((K, K)).extrude(60); th_.append((union(L)+vis) ^ creux)
D = A.DER; ha, ch = D['h']*K, (D['x1']-D['x0'])*K; r0 = D['x0']*K; plan = CS([[(0, 0), (ch, 0), (D['bx']*K+D['ct']*K, ha), (D['bx']*K, ha)]]).offset(-.8, JR).offset(.8, JR); E = 1.6; TX, TL, TP = 2., 8.5, 2.4; der = hull([plan.extrude(1.).translate((0, 0, .3)), plan.offset(-.45, JR).extrude(E)])+boite(TX, TX+TL, -TP, 1.5, 0, E); ca = np.radians(D['cant']); ys = D['y']*K; zp = cote(H0, r0+TX+TL/2, ys)
pd = lambda m, s: (lambda q: q if s > 0 else q.mirror((0, 1, 0)))(pose(m, (r0, ys-.8*np.cos(ca), zp-.3), (1, 0, 0), (0, np.sin(ca), np.cos(ca))))
f = boite(TX-J, TX+TL+J, -TP-.2, 4, -J, E+J)+plan.offset(J, JR).extrude(E+2*J).translate((0, 0, -J))
for s in (1, -1): th_.append(pd(f, s)); tb.append(pd(f, s))
for x, y in ((104*K, 0.), (494*K, 213*K), (494*K, -213*K)): pB += [cyl((x, y, -10.2), (x, y, 0), 1.25, 1.9, n=32), cyl((x, y, -11), (x, y, -10.2), 1.9, n=32), hull([boite(x-2.8, x+2.8, y-2.2, y+2.2, -.5, 0), boite(x-2.1, x+2.1, y-1.7, y+1.7, min(-3, cote(B0, x, y, False)-.6), -.5)])]
xp, zq = F.X_CLOISON*K, F.Z_PROP*K; th_.append(cyl((xp-5, 0, zq), (xp+2, 0, zq), 1.35, n=32))
r = np.linspace(1.2, F.R_PROP*K, 14); a = np.radians(np.linspace(8, -8, 14)); w = 1.7*np.interp(np.linspace(0, 1, 14), [0, .45, 1], [.6, 1, .4]); pg = [(q*np.cos(t)-e*np.sin(t), q*np.sin(t)+e*np.cos(t)) for q, t, e in zip(r, a, w)][::-1]+[(q*np.cos(t)+e*np.sin(t), q*np.sin(t)-e*np.cos(t)) for q, t, e in zip(r, a, w)]; pale = poly(pg).extrude(1.2)
hel = union([pale.rotate((0, 0, 120*k)) for k in range(3)]+[cyl((0, 0, 0), (0, 0, 3.6), 2.1, n=40), cyl((0, 0, 3.6), (0, 0, 7.8), 1.12, n=28)])
mx = lambda m: max(m.decompose(), key=lambda q: q.volume()); haut = mx((H0-union(th_))+(union(pH)-union(th_[-4:]))); bas = mx((B0-union(tb))+union(pB)); gou = hull([cyl((0, 0, .3), (0, 0, 3.2), 1.5, n=32), cyl((0, 0, 0), (0, 0, 3.5), 1.2, n=32)])
os.makedirs(sys.argv[1], exist_ok=True)
for k, m in {'1-dessus': haut, '2-ventre': bas.rotate((180, 0, 0)), '3-derive_x2': der, '4-helice_arriere': hel, '5-goupille_x4': gou}.items():
    b = m.bounding_box(); m = m.translate((-(b[0]+b[3])/2, -(b[1]+b[4])/2, -b[2])).simplify(.004); t = trimesh.Trimesh(*tri(m)); t.export(f'{sys.argv[1]}/{k}.stl'); print(k, np.round(t.extents, 1), round(m.volume()/1000, 1), 'cm3 corps', len(m.decompose()), t.is_watertight)
M_ = {'dessus': haut, 'ventre': bas, 'derive_D': pd(der, 1), 'derive_G': pd(der, -1), 'helice_arriere': hel.rotate((0, -90, 0)).translate((xp+3.8, 0, zq))}
for (a, p), (b, q) in itertools.combinations(M_.items(), 2):
    w = (p ^ q).volume()
    if w > .02: print('COLLISION', a, b, round(w, 2))
pickle.dump({k: (*tri(m), 'b') for k, m in M_.items()}, open(sys.argv[2], 'wb'))

"""Cassette de sustentation : conduit en deux demi-bagues, support moteur en T, volets à lamelles
(dessus et dessous) entraînés par UN servo. Tout est en coordonnées avion, côté droit."""
import numpy as np, forme as F
from solide import *
NL, R_LAM, JEU, EP_LAM = 6, 65.2, 0.5, 0.9       # lamelles : nombre, rayon, jeu, épaisseur
PAS = 2*R_LAM/NL
PROF_AXE, DEC_AXE, DEC_BORD = 2.1, 4.8, 8.5                     # axe sous la peau ; axe / bord de lamelle
R_CORNE, PHI0 = 7.5, np.radians(-115)            # corne : ferme -115°, ouvert -25°
U_CORNE, U_BARRE = 22.4, 19.6
COURSE = R_CORNE*(np.cos(PHI0+np.pi/2)-np.cos(PHI0))
D_FIL = 1.9                                      # passage d'une goupille en filament 1,75
H_MOTEUR = 22.0                                  # face d'appui -> milieu de l'hélice
Z_HELICE = {'AV': 11.5, 'AR': 10.5}
Y_SERVO, L_BRAS = 49.0, 20.0
NERVURE = 2.6                                    # v2 : profondeur de la nervure sous la peau

class Cassette:
    def __init__(s, nom):
        s.nom = nom; s.xf = F.X_AV if nom == 'AV' else F.X_AR; s.yf = F.Y_VENT
        s.z0 = Z_HELICE[nom]-H_MOTEUR                       # plan de joint = face d'appui moteur
        s.zh = lambda u, v: F.z_peau(s.xf+u, s.yf+v)[1]; s.zb = lambda u, v: F.z_peau(s.xf+u, s.yf+v)[0]
        s.lam = [s.lamelle(i, f) for f in (1, -1) for i in range(NL)]
        z = [l['zc'] for l in s.lam]; s.z_servo = .5*(z[0]+z[2*NL-1])
        s.barres = {f: s.barre(f) for f in (1, -1)}
        s.haut, s.bas = s.bagues()
        s.detoure()
    def detoure(s):
        """Retire de chaque lamelle tout ce qui toucherait la bague ou la barre pendant l'ouverture."""
        gab = couronne(lambda t: [(65.75, s.zpt(t, 65.75, -1)-.2), (72, s.zpt(t, 72, -1)-.2), (72, s.zpt(t, 72, 1)+.2), (65.75, s.zpt(t, 65.75, 1)+.2)])
        for l in s.lam:
            f = l['f']; coupe = []
            Q = [s.barres[f]['bout']]+sorted([q['T'] for q in s.lam if q['f'] == f], key=lambda p: p[1])        # v2 : avec le premier bout de barre, qui frottait
            at = lambda p: cyl(p+np.array([U_BARRE-1.4, 0, 0]), p+np.array([U_BARRE+1.35, 0, 0]), 2.35, n=20)
            gb = union([hull([at(Q[k]), at(Q[k+1])]) for k in range(NL)])
            for k in (.12, .25, .37, .5, .62, .75, .87, 1.):
                a = np.pi/2*k; dy, dz = s.dec_barre(k); coupe += [tourne(gab, l['p'], l['d'], -a), tourne(gb.translate((0, f*dy, f*dz)), l['p'], l['d'], -a)]
                if f < 0: coupe += [tourne(s.bas.translate((0, q, -.35)), l['p'], l['d'], -a) for q in (-.3, .3)]
            m = l['m']-union(coupe); l['m'] = max(m.decompose(), key=lambda q: q.volume())
    @staticmethod
    def dec_barre(k):
        ph = PHI0+np.pi/2*k; return R_CORNE*(np.cos(ph)-np.cos(PHI0)), R_CORNE*(np.sin(ph)-np.sin(PHI0))
    # -- lamelle i, face f (+1 dessus, -1 dessous) ; le dessous est le dessus tourné de 180° autour de x
    def lamelle(s, i, f):
        v0, v1 = -R_LAM+i*PAS+JEU/2, -R_LAM+(i+1)*PAS-JEU/2
        if f < 0: v0, v1 = -v1, -v0
        dec = DEC_BORD if i == 0 else DEC_AXE; vh = v0+dec if f > 0 else v1-dec
        zp = (lambda u, v: s.zh(u, v)) if f > 0 else (lambda u, v: s.zb(u, v))
        V = np.linspace(v0, v1, 9); X = np.sqrt(np.maximum(R_LAM**2-V**2, 9.)); t = np.linspace(-1, 1, 41)
        U = np.outer(t, X); VV = np.tile(V, (41, 1)); Zp = zp(U, VV)
        peau = nappe(U, VV, Zp-EP_LAM, Zp) if f > 0 else nappe(U, VV, Zp, Zp+EP_LAM)
        L = np.sqrt(R_LAM**2-(abs(vh)+2.4)**2); a = [np.array([e*L, vh, float(zp(e*(L-1.), vh))-f*PROF_AXE]) for e in (-1, 1)]
        d = (a[1]-a[0])/(2*L); pt = lambda u: a[0]+d*(u+L)
        pieces, trous = [peau], [cyl(pt(-L-5), pt(-L+9.5), D_FIL/2, n=20), cyl(pt(L-9.5), pt(L+5), D_FIL/2, n=20)]
        def ame(u0, u1, w):                                  # voile entre l'axe et la peau
            uu = np.linspace(u0, u1, 9); A, B = np.meshgrid(uu, np.linspace(vh-w, vh+w, 5), indexing='ij')
            za = np.array([pt(q)[2] for q in uu])[:, None]+0*B; zz = zp(A, B)-f*.25
            lo, hi = (za, np.maximum(zz, za+.3)) if f > 0 else (np.minimum(zz, za-.3), za); return nappe(A, B, lo, hi)
        for e in (-1, 1):
            u0, u1 = sorted((e*L, e*(L-9))); pieces += [cyl(pt(u0), pt(u1), 2.1, n=28), ame(u0, u1, 1.5)]
        # v2 : nervure sous toute la lamelle, sinon l'air la bombe. Décalée de l'axe pour ne pas être coupée par le passage de la barre ;
        # pente de 45 à 52° du côté posé sur le plateau : elle s'imprime sans support
        lit = (1 if i == 0 else -1)*f; vn = vh+f*1.6; bord = np.array([vn-lit*.6, vn-lit*.6, vn+lit*.6, vn+lit*NERVURE, vn+lit*NERVURE]); S = []
        for q in np.linspace(-L+7, L-7, 41):
            z = [float(zp(q, w)) for w in bord]; zf = float(zp(q, vn))-f*NERVURE
            S.append([(q, bord[0], z[0]-f*.3), (q, bord[1], zf), (q, bord[2], zf), (q, bord[3], z[3]-f*.7), (q, bord[4], z[4]-f*.3)])
        pieces.append(loft(S))
        zc = pt(U_CORNE)[2]; phi = PHI0 if f > 0 else PHI0+np.pi   # rotation de 180° autour de x
        c = np.array([0, vh, zc]); T = c+R_CORNE*np.array([0, np.cos(phi), np.sin(phi)]); ex = np.array([1.2, 0, 0])
        at = lambda p, r, n=24: cyl(p+[U_CORNE-1.2, 0, 0], p+[U_CORNE+1.2, 0, 0], r, n=n)
        pieces += [hull([at(c, 2.3), at(T, 1.9)]), ame(U_CORNE-1.2, U_CORNE+1.2, 1.8)]
        trous.append(cyl(T+[U_CORNE-3, 0, 0], T+[U_CORNE+3, 0, 0], D_FIL/2, n=20))
        trous.append(boite(U_BARRE-1.9, U_BARRE+1.4, *((v0-1, vh-.6) if f > 0 else (vh+.6, v1+1)), -60, 90))   # encoche : la barre y passe volets ouverts
        m = union(pieces)-union(trous)
        A, B = np.meshgrid(np.linspace(-R_LAM-1, R_LAM+1, 41), np.linspace(v0-6, v1+6, 7), indexing='ij'); zz = np.nan_to_num(zp(A, B), nan=5.)
        m = m ^ (nappe(A, B, zz-60, zz) if f > 0 else nappe(A, B, zz, zz+60))  # rien ne dépasse de la peau
        return dict(m=m, i=i, f=f, p=a[0], d=d, vh=vh, zc=zc, T=T, L=L)
    def barre(s, f):
        P = [l['T'] for l in s.lam if l['f'] == f]; P = sorted(P, key=lambda p: p[1])
        bout = np.array([0, -67.0+(0 if f > 0 else COURSE), P[0][2]]); Q = [bout]+P; ep = 1.1
        at = lambda p, r: cyl(p+np.array([U_BARRE-ep, 0, 0]), p+np.array([U_BARRE+ep, 0, 0]), r, n=24)
        m = union([hull([at(Q[k], 1.9), at(Q[k+1], 1.9)]) for k in range(len(Q)-1)])-union([cyl(q+np.array([U_BARRE-3, 0, 0]), q+np.array([U_BARRE+3, 0, 0]), D_FIL/2 if k else .65, n=20) for k, q in enumerate(Q)])
        return dict(m=m, bout=bout)
    def zpt(s, th, r, f): return float((s.zh if f > 0 else s.zb)(r*np.cos(th), r*np.sin(th)))
    def bagues(s):
        z0 = s.z0; RI, RE = F.R_VEINE, F.R_BAGUE
        haut = couronne(lambda t: [(RI, z0), (RE, z0), (RE, s.zpt(t, RE, 1)), (RI, s.zpt(t, RI, 1))])
        bas = couronne(lambda t: [(RI, z0), (RI, s.zpt(t, RI, -1)), (RE+2.4, s.zpt(t, RE+2.4, -1)), (RE, s.zpt(t, RE, -1)+2.4), (RE, z0)])
        # support moteur en T : une poutre en y, un bras vers l'avant ; la barre basse passe derrière
        H = 7.0; pr = lambda L, w: [(-w/2, z0), (w/2, z0), (w/2, z0-H+2), (0, z0-H), (-w/2, z0-H+2)]
        def poutre(a, b, w):
            a, b = np.array(a, float), np.array(b, float); d = (b-a)/np.linalg.norm(b-a); n = np.array([-d[1], d[0]])
            return loft([[(*(p+n*q), z) for q, z in pr(0, w)] for p in (a, b)])
        T = [poutre((0, -66.6), (0, 66.6), 6), poutre((-66.6, 0), (0, 0), 6), cyl((0, 0, z0-5), (0, 0, z0), 16.5, n=64)]
        tr = [cyl((0, 0, z0-20), (0, 0, z0+1), 4.5)]
        for k in range(4):
            a = np.pi/4+k*np.pi/2; e = np.array([np.cos(a), np.sin(a), 0]); q = [e*8+[0, 0, z0-20], e*9.5+[0, 0, z0-20]]
            tr += [hull([cyl(p, p+[0, 0, 21], 1.65, n=24) for p in q]), hull([cyl(p, p+[0, 0, 16.8], 3.1, n=28) for p in q])]
        bas = union([bas]+T)-union(tr)
        fen, trous = [], []
        for l in s.lam:                                      # trous d'axe des lamelles
            for e in (-1, 1): p = l['p']+l['d']*(l['L']*(1+e)); trous.append(cyl(p-l['d']*e*3, p+l['d']*e*14, 1.0, n=20))
        for f in (1, -1):                                     # fenêtres des barres
            b = s.barres[f]['bout']; w = f*COURSE
            fen.append(boite(U_BARRE-2.4, U_BARRE+2.6, -72, -50, b[2]-(3.6 if f > 0 else 6.6), b[2]+(6.6 if f > 0 else 3.6)))
        fil = cyl((6.5, -75, z0-0), (6.5, -58, z0-0), 3.2, n=24)      # sortie des fils moteur, à cheval sur le joint
        plots = [cyl((67.0*np.cos(a), 67.0*np.sin(a), z0-6), (67.0*np.cos(a), 67.0*np.sin(a), z0+6), .5, n=12) for a in ()]
        c = union(fen+trous+[fil]+plots); return haut-c, bas-c
    def ouvre(s, l, k):
        """Lamelle ouverte de la fraction k (0 fermé, 1 à 90°)."""
        return tourne(l['m'], l['p'], l['d'], np.pi/2*k)
def matrice_rot(p, d, a):
    d = np.array(d)/np.linalg.norm(d); K = np.array([[0, -d[2], d[1]], [d[2], 0, -d[0]], [-d[1], d[0], 0]])
    R = np.eye(3)+np.sin(a)*K+(1-np.cos(a))*K@K; return np.column_stack([R, np.array(p)-R@np.array(p)])
def tourne(m, p, d, a): return m.transform(matrice_rot(p, d, a))

if __name__ == '__main__':
    for n in ('AV', 'AR'):
        c = Cassette(n); zp = Z_HELICE[n]
        disque = cyl((0, 0, zp-4), (0, 0, zp+4), F.R_HELICE+.6, n=96); moteur = cyl((0, 0, c.z0+.05), (0, 0, zp+9), 14.5)
        bague = c.haut+c.bas; pb = []
        for k in (0, .25, .5, .75, 1):
            L = [c.ouvre(l, k) for l in c.lam]
            for l, m in zip(c.lam, L):
                for nom, o in (('hélice', disque), ('moteur', moteur), ('bague', bague)):
                    v = (m ^ o).volume()
                    if v > .5: pb.append((k, 'lam', l['f'], l['i'], nom, round(v, 1)))
            for a in range(len(L)):
                for b in range(a+1, len(L)):
                    v = (L[a] ^ L[b]).volume()
                    if v > .5: pb.append((k, 'lam/lam', a, b, round(v, 1)))
            for f in (1, -1):
                dy, dz = c.dec_barre(k); B = c.barres[f]['m'].translate((0, f*dy, f*dz))
                for nom, o in [('hélice', disque), ('moteur', moteur), ('bague', bague)]+[('lam%d' % l['i'], m) for l, m in zip(c.lam, L)]:
                    v = (B ^ o).volume()
                    if v > .5: pb.append((k, 'barre', f, nom, round(v, 1)))
        m = 1.24e-3; print(n, 'z0 %.1f servo z %.1f' % (c.z0, c.z_servo), 'bagues %.1f + %.1f g (repère : plastique plein à 1,24)' % (c.haut.volume()*m, c.bas.volume()*m), 'lamelles %.1f g' % (sum(l['m'].volume() for l in c.lam)*m), 'barres %.1f g' % (sum(b['m'].volume() for b in c.barres.values())*m), 'corps', [len(l['m'].decompose()) for l in c.lam], len(c.haut.decompose()), len(c.bas.decompose()))
        print('  bouts', c.barres[1]['bout'].round(1), c.barres[-1]['bout'].round(1), 'course', round(COURSE, 1)); print('  collisions', pb)

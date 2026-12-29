"""Réseau de tourbillons (VLM) : portance, foyer, moments et amortissements de la voilure.
Sert à placer le centre de gravité et à nourrir la simulation."""
import json, os, numpy as np, forme as F
RHO = 1.225

def reseau(ns=22, nc=8, plat=None):
    """Panneaux en m. plat=(envergure, corde) : aile rectangulaire d'essai."""
    th = np.linspace(0, np.pi, 2*ns+1)
    if plat: ye = -np.cos(th)*plat[0]/2; ba = lambda y: 0*y; co = lambda y: 0*y+plat[1]; vr = lambda y: 0*y; pm = lambda s: 0*s
    else:    ye = -np.cos(th)*F.DEMI_ENV/1000; ba = lambda y: F.x_ba(y*1000)/1000; co = lambda y: F.corde(y*1000)/1000; vr = lambda y: np.radians(F.vrillage(y*1000)); pm = F.pente_moy
    P = []
    for j in range(2*ns):
        y1, y2 = ye[j], ye[j+1]; ym = (y1+y2)/2
        for i in range(nc):
            s0 = i/nc; f = lambda y, s: np.array([ba(y)+s*co(y), y, 0.0])
            a, b = f(y1, s0+.25/nc), f(y2, s0+.25/nc); sc = s0+.75/nc
            P.append((a, b, f(ym, sc), pm(sc)-vr(ym), (y2-y1)*co(ym)/nc, ym, sc))
    return [np.array(v) for v in zip(*P)]

def seg(p, a, b):
    r1 = p-a; r2 = p-b; cr = np.cross(r1, r2); n2 = (cr**2).sum(-1)+1e-12
    l1 = np.linalg.norm(r1, axis=-1); l2 = np.linalg.norm(r2, axis=-1)
    k = ((b-a)*(r1/l1[..., None]-r2/l2[..., None])).sum(-1)/(4*np.pi*n2)
    return cr*k[..., None]

class VLM:
    def __init__(s, x_cg, **k):
        s.A, s.B, s.C, s.pente, s.dS, s.ym, s.sc = reseau(**k)
        s.cg = np.array([x_cg, 0, 0]); inf = np.array([50., 0, 0])
        def w(pts):
            p = pts[:, None, :]; a = s.A[None]; b = s.B[None]
            return seg(p, a+inf, a)+seg(p, a, b)+seg(p, b, b+inf)
        s.M = w(s.C)[..., 2]; s.mil = (s.A+s.B)/2; s.Wm = w(s.mil)
        s.inv = np.linalg.inv(s.M); s.S = s.dS.sum()
        s.b = s.B[:, 1].max()-s.A[:, 1].min()
        yy = np.linspace(0, s.b/2, 400); c = k.get('plat', (0, 0))[1]+0*yy if 'plat' in k else F.corde(yy*1000)/1000
        s.cma = 2/s.S*np.trapezoid(c*c, yy)
    def calc(s, alpha=0, p=0, q=0, r=0, elev=0, ail=0, V=15.):
        """alpha en rad ; p,q,r en rad/s ; elev/ail en rad (positif = bord de fuite vers le bas)."""
        def vloc(P):  # vitesse de l'air vue par le point (x arrière, z haut)
            v = np.zeros_like(P); d = P-s.cg
            v[:, 0] = V*np.cos(alpha)-r*d[:, 1]*1.0
            v[:, 2] = V*np.sin(alpha)+q*d[:, 0]*1.0+p*d[:, 1]
            return v
        pente = s.pente.copy(); g = (abs(s.ym)*1000 > F.Y_ELEV[0]) & (abs(s.ym)*1000 < F.Y_ELEV[1]) & (s.sc > 1-F.C_ELEV)
        pente = pente-np.where(g, elev+ail*np.sign(s.ym), 0)
        v = vloc(s.C); G = s.inv @ (-(v[:, 2]-v[:, 0]*pente))
        vm = vloc(s.mil)+np.einsum('ijk,j->ik', s.Wm, G)
        Fo = RHO*G[:, None]*np.cross(vm, s.B-s.A); M = np.cross(s.mil-s.cg, Fo)
        Q = .5*RHO*V*V*s.S; f = Fo.sum(0); m = M.sum(0)
        L = f[2]*np.cos(alpha)-f[0]*np.sin(alpha); D = f[0]*np.cos(alpha)+f[2]*np.sin(alpha)
        # moments ramenés au sens aéronautique : roulis + = aile droite basse, tangage + = cabré, lacet + = nez à droite
        return dict(CL=L/Q, CDi=D/Q, Cl=-m[0]/Q/s.b, Cm=m[1]/Q/s.cma, Cn=-m[2]/Q/s.b)

if __name__ == '__main__':
    # Contrôle : aile rectangulaire, allongement 8, la théorie donne CLa = 4,6 à 4,8 /rad
    t = VLM(0.05, plat=(1.6, .2)); d = np.radians(2)
    print('essai allongement 8 : CLa = %.2f /rad' % ((t.calc(d)['CL']-t.calc(0)['CL'])/d))
    v = VLM(F.X_CG/1000); e = 1e-2; V = 15.
    a0, a1 = v.calc(0), v.calc(e); arr = lambda x: float(round(x, 4))
    CLa = (a1['CL']-a0['CL'])/e; Cma = (a1['Cm']-a0['Cm'])/e; x_np = F.X_CG/1000-Cma/CLa*v.cma
    R = dict(S=arr(v.S), b=arr(v.b), cma=arr(v.cma), x_foyer=arr(x_np), marge=arr(-Cma/CLa), CL0=arr(a0['CL']), CLa=arr(CLa), Cm0=arr(a0['Cm']), Cma=arr(Cma))
    for k in ('elev', 'ail'):
        r = v.calc(**{k: e}); R[k] = {n: arr((r[n]-a0[n])/e) for n in r}
    a = np.radians(5)
    for k, l in (('p', v.b), ('q', v.cma), ('r', v.b)):
        r = v.calc(a, **{k: e}); z = v.calc(a); R[k] = {n: arr((r[n]-z[n])/(e*l/2/V)) for n in r}
    cl = [v.calc(np.radians(d)) for d in (0, 4, 8)]; R['k_induit'] = arr((cl[2]['CDi']-cl[0]['CDi'])/(cl[2]['CL']**2-cl[0]['CL']**2))
    print(json.dumps(R, indent=1))
    CL = F.MASSE*9.81/(.5*RHO*16**2*v.S); al = (CL-R['CL0'])/CLa; print('croisiere 16 m/s : CL %.3f alpha %.1f deg, elevons %.1f deg' % (CL, np.degrees(al), np.degrees(-(R['Cm0']+Cma*al)/R['elev']['Cm'])))
    json.dump(R, open('aero.json', 'w'), indent=1)

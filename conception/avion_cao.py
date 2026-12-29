"""ÉLANION — toutes les pièces imprimées, en coordonnées avion (côté droit, puis miroir)."""
import numpy as np, forme as F
from solide import *
from cassette import *
import manifold3d
from train import Jambe, Z_SOL
JR = manifold3d.JoinType.Round
XC = F.X_LONG1                       # plan de coupe avant/arrière = axe du longeron principal
Z1, Z2, X_CABLE, Z_CABLE = 3.0, 2.0, 440.0, 3.0
DB = 38.6                        # demi-largeur de la soute
SANGLES = (77., 176.)            # une sangle de 15 mm en travers de chaque batterie : début des fentes du plancher (18 mm)
Y0 = 40.0                        # joint fuselage / aile
SOMME = 100.0                    # joues du nez : coupe à 45° sur x + y = 100
X_FA, X_FR = 165.0, 410.0        # coupes du fuselage

def voilure(y0, y1, avec_dos=False):
    Y = np.unique(np.concatenate([np.arange(y0, y1, 2.5 if y1 <= 45 else 6.), [y1], np.clip([612., 614, 616, 617.5, 618.8, 619.6], y0, y1)]))
    s = (1-np.cos(np.linspace(0, np.pi, 72)))/2; S = []
    for y in Y:
        c, x0 = float(F.corde(y)), float(F.x_ba(y)); x = x0+s*c; b, h = F.z_surface(x, y)
        q = np.clip((y-610)/10, 0, 1); k = np.sqrt(max(1-q*q, .02)); m = (b+h)/2; b, h = m+(b-m)*k, m+(h-m)*k
        if avec_dos: h = h+F.dos(x, y)
        S.append(np.vstack([np.column_stack([x, 0*x+y, h]), np.column_stack([x, 0*x+y, b])[:0:-1]]))
    return loft(S)

# ---------- outils de découpe du côté droit ---------------------------------
def coupes_aile(cs):
    L = [cyl((XC, -1, Z1), (XC, 251, Z1), F.D_LONG1/2+.15), cyl((F.X_LONG2, -1, Z2), (F.X_LONG2, 501, Z2), F.D_LONG2/2+.15),
         cyl((X_CABLE, 30, Z_CABLE), (X_CABLE, 384, Z_CABLE), 3.6)]
    for c in cs.values():
        o = np.array([c.xf, c.yf, 0]); T = lambda m: m.translate(tuple(o)); zs = c.z_servo
        L.append(T(cyl((0, 0, -80), (0, 0, 90), F.R_TROU, n=144)))
        L.append(T(couronne(lambda t: [(64, c.zpt(t, 66, -1)-8), (F.R_TROU+2.6, c.zpt(t, F.R_TROU+2.6, -1)-8), (F.R_TROU+2.6, c.zpt(t, F.R_TROU+2.6, -1)), (F.R_TROU, c.zpt(t, F.R_TROU, -1)+2.7), (64, c.zpt(t, F.R_TROU, -1)+2.7)])))
        zt, zb = c.barres[1]['bout'][2], c.barres[-1]['bout'][2]
        L.append(boite(c.xf+U_BARRE-5, c.xf+U_BARRE+6, 36, 62, zb-6, zt+7))                       # débattement du bras
        L.append(boite(c.xf+U_BARRE+5.9, c.xf+U_BARRE+31, 36, 56.5, zs-22.5, zs+11.5))            # logement du servo
        L.append(cyl((c.xf+6.5, 30, c.z0), (c.xf+6.5, 62, c.z0), 4))                              # fils moteur
    # servo d'élevon, couché, ouvert dessous
    zb = float(F.z_surface(431, 395)[0]); L += [boite(414, 447.5, 381.5, 411, zb-5, zb+13.4), boite(424, 449, 410.5, 419, zb-5, zb+11.5)]
    # goupilles de joint (piques à brochette de 3 mm)
    for y, P in {Y0: [(90, 4), (175, 4), (335, 4), (492, 1)], 125: [(107, 3), (485, 1), (525, 1)], 206: [(178, 5), (235, 8), (320, 4), (500, 2)], 440: [(378, 4), (505, 5)]}.items():
        L += [cyl((x, y-11, z), (x, y+11, z), 1.6, n=20) for x, z in P]
    return L
# ---------- élevon ------------------------------------------------------------
def x_charniere(y): return F.x_bf(y)-F.C_ELEV*F.corde(y)
def prisme_elevon(y0, y1, dx, biseau):
    """Volume derrière la charnière (articulée par ruban sur le dessus)."""
    S = []
    for y in np.linspace(y0, y1, 9):
        x = float(x_charniere(y))+dx; h = float(F.z_surface(x, y)[1]); S.append([(x, y, h+3), (700, y, h+3), (700, y, -60), (x+(h+60)*biseau, y, -60)])
    return loft(S)

# ---------- dérive ------------------------------------------------------------
DER = dict(y=150., x0=430., x1=553., h=178., bx=98., ct=70., cant=25.)
def derive(gauche_ou_droite=0):
    D = DER; pr = lambda c, n=36: (lambda s: (s*c, 5*.095*c*(.2969*np.sqrt(s)-.126*s-.3516*s**2+.2843*s**3-.1036*s**4)))((1-np.cos(np.linspace(0, np.pi, n)))/2)
    z0, z1 = [float(F.z_surface(x, D['y'])[1]) for x in (D['x0'], D['x1'])]; pente = (z1-z0)/(D['x1']-D['x0']); S = []
    for h in np.concatenate([np.linspace(-14, D['h']-8, 24), D['h']-8+8*np.sin(np.linspace(.2, np.pi/2*.97, 7))]):
        q = max(h, 0)/D['h']; c = (D['x1']-D['x0'])*(1-q)+D['ct']*q; r = np.clip((h-(D['h']-8))/8, 0, 1); k = np.sqrt(max(1-r*r, .02)); bx = D['bx']*q+(1-k)*c*.25; c = c*(1-(1-k)*.35)
        x, e = pr(c); e = np.maximum(e, .45*np.clip(x/c*6, 0, 1))*k
        S.append(np.vstack([np.column_stack([x+bx, e, 0*x+h]), np.column_stack([x+bx, -e, 0*x+h])[:0:-1]]))
    f = loft(S)
    if gauche_ou_droite:                                  # nom gravé (0,5 mm) sur la face extérieure
        nom = pose(texte('ÉLANION', 11, 40), (81.21, 0, 34.17), (-gauche_ou_droite, 0, 0), (0, 0, 1))
        f = f-((f-f.translate((0, -.5, 0))) ^ nom.translate((0, 0 if gauche_ou_droite > 0 else 40, 0)))
    f = f.rotate((-D['cant'], 0, 0)).translate((D['x0'], D['y'], (z0+z1)/2))
    n = np.array([-pente, 0, 1])/np.hypot(pente, 1); f = f.trim_by_plane(tuple(n), float(n@np.array([D['x0'], D['y'], z0-1.0])))
    ax = np.array([0, np.sin(np.radians(D['cant'])), np.cos(np.radians(D['cant']))]); br = []
    for x in (472., 512.):
        p = np.array([x, D['y'], z0+pente*(x-D['x0'])]); br.append(cyl(p-ax*15, p+ax*42, 2.1, n=24))
    return f, br, n

# ---------- fuselage, trappes, bloc moteur -------------------------------------
def dalle_x(x0, x1, ymax, dz_haut, dz_bas_abs=None, n=60):
    """Solide |y|<ymax entre une cote basse et la peau du dos décalée de dz."""
    X, Y = np.meshgrid(np.linspace(x0, x1, n), np.linspace(-ymax, ymax, 33), indexing='ij'); b, h = F.z_peau(X, Y)
    return nappe(X, Y, 0*X+dz_bas_abs if dz_bas_abs is not None else b+2.0, h+dz_haut)
def fuselage():
    ext = d = voilure(-Y0, Y0, True)
    prof = lambda x, y, zb, zh: [(x, -y, zb), (x, y, zb), (x, y, zh), (x, -y, zh)]
    def soute(marge_h):
        S = []
        for x in np.linspace(-42, 402, 64):
            f = np.clip(min((x+42)/44, (402-x)/44), 0, 1); y = 9+(DB-9)*f; b, h = float(F.z_peau(x, y)[0])+1.7, float(F.z_peau(x, min(y, DB))[1])-marge_h
            m = 2.; q = .5+.5*f; zb = m-(m-b)*q; zh = m+(h-m)*q; S.append(prof(x, y, float(zb), float(zh)))
        return loft(S)
    corps = d-soute(4.6)
    r2 = np.sqrt(.5); za, zr = float(F.z_peau(-24, 0.)[1]), float(F.z_peau(392, 0.)[1])   # bouts à 45° : s'impriment sans support
    ouv = dalle_x(-24, 392, 31.0, 5.0, 0.0).trim_by_plane((r2, 0, r2), (-24+za)*r2).trim_by_plane((-r2, 0, r2), (-392+zr)*r2)                                   # ouverture d'accès
    feuil = dalle_x(-31, 399, 36.2, 5.0, -5.0)-dalle_x(-36, 404, 37.5, -1.75, -30.0)   # feuillure des trappes
    corps = corps-ouv-feuil
    pont = (boite(-22, 392, -DB-.5, DB+.5, -13.6, -12.0)-union([boite(x, x+24, -4, 4, -20, 0) for x in (215, 295, 335, 365)])-union([boite(x, x+18, s*26-2, s*26+2, -20, 0) for x in SANGLES for s in (-1, 1)])) ^ ext
    bossage = (boite(97, 164.9, -DB-.5, DB+.5, -60, -12.8)+boite(6, 98, -16, 19, -60, -12.8)+boite(201, 245, -16, 16, -60, -27.5)) ^ ext      # assises du berceau de train et du capteur optique
    corps = union([corps, pont, bossage])-boite(SANGLES[0]-1, SANGLES[0]+19, -17, 20, -17.4, -13.6)      # la sangle de devant traverse le bloc du pied avant, sous le plancher
    vis = [cyl((X_FR-12, y, z), (X_FR+20, y, z), 1.6, n=24) for y, z in ((-24, 2), (24, 2), (0, 32))]
    passage = [cyl((X_FR-30, 0, 10), (X_FR+20, 0, 10), 9, n=40)]
    pitot = [cyl((-140, 0, 3), (-5, 0, 3), 2.6, n=28)]
    optique = [boite(206, 239.6, -10.6, 10.6, -60, -11), boite(168, 200, -4, 4, -13.7, -11)]                  # MTF-01P : il regarde le sol à travers le ventre
    aim = [cyl((x, s*34, 0), (x, s*34, 90), 3.1, n=28) ^ dalle_x(x-5, x+5, 38, -1.7, float(F.z_peau(x, 34.)[1])-1.75-2.2, 6) for x in (-12, 158, 200, 384) for s in (-1, 1)]
    corps = corps-union(vis+passage+pitot+aim+optique)
    tr = []
    for (x0, x1) in ((-30.6, 182.8), (183.2, 398.6)):
        t = (dalle_x(x0, x1, 35.9, 0.0, -5.0)-dalle_x(x0-9, x1+9, 40, -1.6, -30.0))
        if x0 < 0:                                          # visière en creux (0,7 mm), à peindre si tu veux
            v = CS([[(-4, -15), (12, -23), (40, -20), (45, 0), (40, 20), (12, 23), (-4, 15), (-8, 0)]]).offset(3, JR).extrude(90)
            t = t-(v-dalle_x(x0-9, x1+9, 40, -.7, -30.0))
        tr.append(t)
    ouies = [boite(x, x+3.2, s*20-9, s*20+9, 0, 90) for x in (338, 346, 354, 362) for s in (-1, 1)]
    tr[1] = tr[1]-union(ouies)
    return ext, corps, tr[0], tr[1]
def bloc_moteur(ext):
    cale = ext ^ boite(X_FR, 600, -Y0, Y0, -80, 90)
    def anneau(x, r, zc, n=64):
        a = np.linspace(0, 2*np.pi, n, endpoint=False); return np.column_stack([0*a+x, r*np.cos(a), zc+r*np.sin(a)])
    X = np.linspace(X_FR, F.X_CLOISON, 12); R = np.interp(X, [X_FR, 500, F.X_CLOISON], [22., 21., 18.5]); Zc = np.interp(X, [X_FR, 500, F.X_CLOISON], [16., 21., F.Z_PROP])
    n = loft([anneau(x, r, z) for x, r, z in zip(X, R, Zc)])
    b = cale+n; XI = np.linspace(X_FR-1, F.X_CLOISON-4.5, 12); c = loft([anneau(x, min(float(np.interp(x, X, R))-1.8, 13+max(0, F.X_CLOISON-4.5-x)), float(np.interp(x, X, Zc))) for x in np.append(XI[:-1], [F.X_CLOISON-8.5, F.X_CLOISON-4.5])])
    tr = [cyl((540, 0, F.Z_PROP), (600, 0, F.Z_PROP), 5, n=36)]
    for k in range(4):
        a = np.pi/4+k*np.pi/2; e = np.array([0, np.cos(a), np.sin(a)]); q = [np.array([560, 0, F.Z_PROP])+e*r for r in (8, 9.5)]; tr.append(hull([cyl(p, p+[30, 0, 0], 1.65, n=24) for p in q]))
    tr.append(hull([cyl((553+u, y, 0), (553+u, y, 80), 2.5, n=20) for u in (0, 8) for y in (-8, 8)]) ^ boite(500, 600, -30, 30, F.Z_PROP, 90))   # fente : sortie d'air et des fils
    plein = [cyl((X_FR, y, z), (X_FR+16, y, z), 4.2, n=32) for y, z in ((-24, 2), (24, 2), (0, 32))]
    b = b-c+(union(plein) ^ (cale+n)); vis = [cyl((X_FR-1, y, z), (X_FR+15, y, z), 1.3, n=20) for y, z in ((-24, 2), (24, 2), (0, 32))]
    return b-union(tr+vis)

def pieces():
    P = {}; cs = {n: Cassette(n) for n in ('AV', 'AR')}; cut = coupes_aile(cs)
    ext, corps, tav, tar = fuselage(); lat = union(cut); lat2 = lat+lat.mirror((0, 1, 0))
    tn, ta = Jambe('nez'), Jambe('aile'); vide = lambda j: j.avion(union([j.trou, j.balaye, j.degage])); corps = corps-lat2-vide(tn)-cyl((150, 33, -20), (172, 30, -14), 3, n=20)
    # largeur utile : on ferme la peau côté joint, on ne garde que les passages
    n45 = (-1/np.sqrt(2), -1/np.sqrt(2), 0); joue = voilure(Y0-.01, 95).trim_by_plane(n45, -SOMME/np.sqrt(2)); joue = joue+joue.mirror((0, 1, 0))
    P['fuselage_avant'] = (corps ^ boite(-90, X_FA, -60, 60, -90, 120))+joue; P['fuselage_arriere'] = corps ^ boite(X_FA, X_FR, -60, 60, -90, 120)
    P['trappe_avant'], P['trappe_arriere'] = tav, tar; P['bloc_moteur'] = max((bloc_moteur(ext)-lat2).decompose(), key=lambda q: q.volume())
    f, br, n = derive(); passe = cyl((470, 178, -5.6), (438, 178, -1.5), 2.6, n=20)
    aile = voilure(Y0, F.DEMI_ENV); ye0, ye1 = F.Y_ELEV
    fixe = aile-union(cut+[vide(ta), passe, f]+br)-prisme_elevon(ye0-.8, ye1+.8, 0, 0)
    el = (aile ^ prisme_elevon(ye0, ye1, .7, np.tan(np.radians(30))))
    seg = {'D1': (-90, XC, Y0, 125), 'D2': (XC, 700, Y0, 125), 'D3': (0, XC, 125, 206), 'D4': (XC, 700, 125, 206), 'D5': (0, XC, 206, 440), 'D6': (XC, 700, 206, 440), 'D7': (0, 700, 440, 700)}
    for k, (x0, x1, y0, y1) in seg.items():
        m = fixe ^ boite(x0, x1, y0, y1, -90, 120)
        if k == 'D1': m = m.trim_by_plane((1/np.sqrt(2), 1/np.sqrt(2), 0), SOMME/np.sqrt(2))
        P[k] = max(m.decompose(), key=lambda q: q.volume())
    P['elevon'] = el-guignol(.12); P['derive'], P['derive_g'] = [max((derive(q)[0]-union(br)).decompose(), key=lambda c: c.volume()) for q in (1, -1)]
    for n_, c in cs.items():
        T = lambda m: m.translate((c.xf, c.yf, 0)); P[f'{n_}_bague_haut'], P[f'{n_}_bague_bas'] = T(c.haut), T(c.bas)
        for g, s in ((1, 'H'), (-1, 'B')): P[f'{n_}_barre_{s}'] = T(c.barres[g]['m'])
        for l in c.lam: P[f"{n_}_{'H' if l['f'] > 0 else 'B'}{l['i']+1}"] = T(l['m'])
        P[f'{n_}_bras'] = bras(c)
    for n_, j in (('nez', tn), ('aile', ta)):              # pièces du train, jambe RENTRÉE
        P[f'jambe_{n_}'], P[f'semelle_{n_}'], P[f'berceau_{n_}'], P[f'biellette_{n_}'] = j.avion(j.lame), j.avion(j.semelle), j.avion(j.berceau), j.avion(j.bras)
    P['guignol'] = guignol(); P['platine'] = platine()
    return P, cs, dict(nez=tn, aile=ta)
def bras(c):
    x = c.xf+U_BARRE; y, z = Y_SERVO, c.z_servo; a = np.arcsin(COURSE/2/L_BRAS); u = np.array([0, -np.sin(a), np.cos(a)]); o = np.array([x, y, z]); ex = np.array([1.2, 0, 0])
    at = lambda q, r: cyl(o+u*q-ex, o+u*q+ex, r, n=28)
    return union([hull([at(0, 5.2), at(L_BRAS, 2.4)]), hull([at(0, 5.2), at(-L_BRAS, 2.4)])])-union([cyl(o+u*q-3*ex, o+u*q+3*ex, r, n=20) for q, r in ((L_BRAS, .65), (-L_BRAS, .65), (0, 2.6), (8, .6), (-8, .6), (12.5, .6), (-12.5, .6))])
def platine():
    """Support de la carte à trous 50 x 70 mm du contrôleur de vol, au centre de gravité, au-dessus du longeron."""
    x, h = 277.0, 12.4; m = boite(x-37, x+37, -27, 27, h, h+1.6)
    pieds = [cyl((x+a, b, -12), (x+a, b, h+.1), 3.2, n=28)+cyl((x+a, b, -12), (x+a, b, -10.6), 6, n=36) for a in (-32, 32) for b in (-22, 22)]
    trous = [boite(x-22+13*i, x-14+13*i, -18+13*j, -10+13*j, h-1, h+3) for i in range(4) for j in range(3)]; fl = pose(texte('AVANT', 5, 2), (x-31.5, 0, h+1.1), (0, 1, 0), (-1, 0, 0))
    return union([m]+pieds)-union(trous+[fl])
Y_GUI = 416.0
def guignol(jeu=0.):
    x = float(x_charniere(Y_GUI)); b = float(F.z_surface(x+14, Y_GUI)[0]); e = np.array([0, 1.0+jeu, 0]); at = lambda q, r: cyl(np.array(q)-e, np.array(q)+e, r, n=24)
    return (hull([at((x+4, Y_GUI, b-13), 2.6), at((x+9, Y_GUI, b+1), 2), at((x+27, Y_GUI, b+1), 2)])+boite(x+10-jeu, x+26+jeu, Y_GUI-1-jeu, Y_GUI+1+jeu, b, b+5+jeu))-cyl((x+4, Y_GUI-3, b-13), (x+4, Y_GUI+3, b-13), .65, n=16)

if __name__ == '__main__':
    import time; t = time.time(); P, cs, tr = pieces(); print('%.1f s' % (time.time()-t))
    for k, m in P.items():
        if k[:2] in ('AV', 'AR') and k[3] in 'HB': continue
        b = m.bounding_box(); print('%-18s vol %7.1f cm3  aire %6.0f cm2  corps %d  boite %s' % (k, m.volume()/1e3, m.surface_area()/100, len(m.decompose()), [round(b[i+3]-b[i]) for i in range(3)]))

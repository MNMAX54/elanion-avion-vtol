"""Composants du commerce redessinés en détail (mm), pour les gros plans de la visite guidée.
Usage : python composants.py avion.pkl visite.pkl      Chaque composant = liste de (matière, solide, groupe mobile)."""
import sys, pickle, numpy as np, forme as F, avion_cao as A
from solide import *
from accessoires import helice
from cassette import H_MOTEUR, Z_HELICE
rng = np.random.default_rng(3)
def bt(cx, cy, z, dx, dy, h, r=0):
    """Boîte centrée en (cx, cy), posée à z, coins arrondis de rayon r."""
    if not r: return boite(cx-dx/2, cx+dx/2, cy-dy/2, cy+dy/2, z, z+h)
    return CS.square((dx-2*r, dy-2*r), True).offset(r, m3.JoinType.Round, 2., 32).extrude(h).translate((cx, cy, z))
def doux(cx, cy, z, dx, dy, h, r=.8):
    """Pavé aux arêtes toutes arrondies."""
    return hull([M.sphere(r, 20).translate((cx+a*(dx/2-r), cy+b*(dy/2-r), z+(r if c < 0 else h-r))) for a in (-1, 1) for b in (-1, 1) for c in (-1, 1)])
def tx(s, h, x, y, z, a=0, ep=.06): return texte(s, h, ep).rotate((0, 0, a)).translate((x, y, z))
def fil(P, r, n=14):
    """Fil souple passant par les points P (Catmull-Rom)."""
    P = np.array(P, float); Q = np.vstack([2*P[0]-P[1], P, 2*P[-1]-P[-2]]); C = []
    for i in range(1, len(Q)-2):
        for t in np.linspace(0, 1, 12, endpoint=False): a, b, c, d = Q[i-1:i+3]; C.append(.5*(2*b+(c-a)*t+(2*a-5*b+4*c-d)*t*t+(3*b-a-3*c+d)*t**3))
    C.append(P[-1]); C = np.array(C); T = np.gradient(C, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]; u = np.cross(T[0], [0, 0, 1.]); u = u if np.linalg.norm(u) > .1 else np.cross(T[0], [0, 1., 0]); u /= np.linalg.norm(u); S = []; th = np.linspace(0, 2*np.pi, n, endpoint=False)
    for p, t in zip(C, T): u = u-t*(u@t); u /= np.linalg.norm(u); v = np.cross(t, u); S.append(p+r*(np.outer(np.cos(th), u)+np.outer(np.sin(th), v)))
    return loft(S)
def puce(L, cx, cy, z, dx, dy, h, pattes=0, nom='', cotes='xy', ht=None):
    L.append(('puce', bt(cx, cy, z+.05, dx, dy, h, .12), '')); L.append(('blanc_doux', cyl((cx-dx*.36, cy+dy*.36, z+h+.05), (cx-dx*.36, cy+dy*.36, z+h+.08), min(dx, dy)*.055, n=16), ''))
    for q in range(pattes):
        t = (q-(pattes-1)/2)/pattes*.9
        for s in (-1, 1):
            if 'y' in cotes: L.append(('etain', bt(cx+t*dx, cy+s*(dy/2+.08), z, dx/pattes*.42, .5, .18), ''))
            if 'x' in cotes: L.append(('etain', bt(cx+s*(dx/2+.08), cy+t*dy, z, .5, dy/pattes*.42, .18), ''))
    if nom: L.append(('blanc_doux', tx(nom, ht or min(dy*.2, dx/len(nom)*1.0), cx, cy, z+h+.05, ep=.03), ''))
def cms(L, P, z, l=1., a=0):
    """Petits composants soudés (résistances, condensateurs)."""
    for i, (x, y) in enumerate(P):
        r = lambda m: m.rotate((0, 0, a)).translate((x, y, z)); L.append(('beige' if i % 3 else 'puce', r(bt(0, 0, .02, l*.56, l*.5, l*.42)), '')); [L.append(('etain', r(bt(s*l*.38, 0, 0, l*.26, l*.54, l*.46)), '')) for s in (-1, 1)]
def plaque(L, mat, dx, dy, ep, trous=(), z=0, r=1., rt=.5, anneau=.45, mat_a='or'):
    c = CS.square((dx-2*r, dy-2*r), True).offset(r, m3.JoinType.Round, 2., 32)
    if len(trous): h = CS.batch_boolean([CS.circle(rt, 14).translate(tuple(p)) for p in trous], OP.Add); c = c-h; g = CS.batch_boolean([CS.circle(rt+anneau, 20).translate(tuple(p)) for p in trous], OP.Add)-h; L.append((mat_a, g.extrude(ep+.08).translate((0, 0, z-.04)), ''))
    L.append((mat, c.extrude(ep).translate((0, 0, z)), ''))
def broches(L, P, z0, z1, plast=True):
    for x, y in P:
        L.append(('or', bt(x, y, z0, .62, .62, z1-z0), '')); L.append(('etain', cyl((x, y, z1-1.5), (x, y, z1-.7), .85, .4, n=16), ''))
        if plast: L.append(('noir', bt(x, y, z0+2.6, 2.5, 2.5, 2.3, .3), ''))
def xt60(L, p, a):
    """Connecteur XT60 jaune, contacts vers +x."""
    q = []; q.append(('jaune', hull([bt(0, 0, -4, 1, 15.6, 8).translate((-8, 0, 0)), bt(0, -.8, -4, 1, 14, 8).translate((8, 0, 0))])-bt(6, 0, -3, 12, 13, 6), '')); q += [('or', cyl((-6, s*3.6, 0), (6.5, s*3.6, 0), 1.75, n=24), '') for s in (-1, 1)]; q.append(('jaune', bt(-10, 0, -3.4, 5, 13.6, 6.8, .8), ''))
    L += [(m, s.rotate((0, 0, a)).translate(tuple(p)), g) for m, s, g in q]
# ---------------------------------------------------------------- composants
def pitot():
    L = [('metal', cyl((-62, 0, 0), (32, 0, 0), 2.0, n=40)-cyl((-63, 0, 0), (-40, 0, 0), .75, n=20)-union([cyl((-44, 0, 0), (-44, 5*np.cos(t), 5*np.sin(t)), .35, n=10) for t in np.arange(6)*np.pi/3]), ''), ('metal', cyl((-66, 0, 0), (-62, 0, 0), 1.15, 2., n=40)-cyl((-67, 0, 0), (-60, 0, 0), .75, n=20), '')]
    L += [('metal', cyl((32, 0, 0), (38, 0, 0), 2.7, n=40), ''), ('metal', cyl((36, 0, 0), (44, 0, 0), 1.3, n=24), ''), ('metal', cyl((35, 0, 0), (35, 8, 0), 1.2, n=24), '')]
    z = -7; plaque(L, 'pcb_noir', 19, 17, 1.6, [(66+7.2-66, y) for y in (-3.8, -1.3, 1.3, 3.8)], z=0, r=1.2); L[-2:] = [(m, s.translate((66, 0, z)), g) for m, s, g in L[-2:]]
    L += [('puce', doux(63, 0, z+1.6, 10, 12.4, 5.6, .5), ''), ('puce', cyl((58.5, 3, z+4.6), (52, 3, z+4.6), 1.15, n=24), ''), ('puce', cyl((58.5, -3, z+4.6), (52, -3, z+4.6), 1.15, n=24), ''), ('blanc_doux', tx('MS4525DO', 1.35, 63, 1.4, z+7.2), ''), ('blanc_doux', tx('AIRSPEED', 1.1, 63, -1.4, z+7.2), '')]; cms(L, [(70.5, 6.6), (70.5, -6.6), (72.8, 6.6)], z+1.6, 1.2)
    L += [('silicone', fil([(38, 0, 0), (44, -.4, 0), (49, -2.4, -1.4), (54, -3, z+4.6), (57.5, -3, z+4.6)], 1.9), ''), ('silicone', fil([(35, 5, 0), (35.3, 10, 0), (41, 13.5, -.6), (48, 8, -1.8), (54, 3, z+4.6), (57.5, 3, z+4.6)], 1.9), '')]
    for i, m in enumerate(('rouge', 'noir', 'jaune_fil', 'blanc_fil')): y = -3.8+2.54*i; L.append((m, fil([(73.2, y, z+1.4), (76, y, z+2.6), (84, y*.8, z+1.5), (96, y*.6-2, z-2)], .62), ''))
    return L
def esc4():
    L = []; plaque(L, 'pcb_noir', 42, 42, 1.6, [(a*15.25, b*15.25) for a in (-1, 1) for b in (-1, 1)], r=3, rt=1.6, anneau=1.1); z = 1.6
    for x in (-9.4, -3.6, 3.6, 9.4):
        for y in (-15.5, -9.3, -3.1, 3.1, 9.3, 15.5):
            if abs(x) > 9 and abs(y) > 15: x_ = x*.93
            else: x_ = x
            L += [('puce', bt(x_, y, z+.05, 4.9, 5.4, .95, .15), ''), ('blanc_doux', tx('4080', 1.0, x_, y, z+1, ep=.03), '')]+[('etain', bt(x_+q*1.27, y+s*2.95, z, .55, .6, .22), '') for q in (-1.5, -.5, .5, 1.5) for s in (-1, 1)]
    for s in (-1, 1):
        for y in (-10.2, -6.4, -2.6, 2.6, 6.4, 10.2): L += [('or', bt(s*19.1, y, z-.02, 3.6, 3.1, .1, .4), ''), ('etain', M.sphere(1.25, 24).scale((1.15, 1, .55)).translate((s*19.1, y, z)), '')]
        for y in (-8, 8): puce(L, s*14.6, y, z, 3, 3, .8, 5)
        cms(L, [(s*14.6, y) for y in (-4.8, -3, 0, 3, 4.8)], z, 1.1)
    for y, m in ((-5.2, 'rouge'), (5.2, 'noir')): L += [('or', bt(0, 0, 0, 1, 1, .1), '')][:0]+[('etain', doux(19.5+1, 0, 0, 1, 1, 1, .3), '')][:0]
    for y, m in ((-5.4, 'rouge'), (5.4, 'noir')): L += [('etain', M.sphere(3.0, 28).scale((1.1, 1, .5)).translate((y, 19.6, z)), ''), (m, fil([(y, 19.5, z+1.6), (y, 27, z+2.6), (y*1.0, 38, z+2.2), (y*.66, 49, z+1.2)], 2.0, 20), '')]
    M_ = []; xt60(M_, (0, 0, 0), 90); L += [(m, s.translate((0, 60, z+1.2)), g) for m, s, g in M_]
    c = lambda a, b, r, r2=None: cyl((16.5, a, 5.6), (16.5, b, 5.6), r, r2, 48); L += [('condo', c(24, 48, 6.25), ''), ('condo', c(23.4, 24, 5.7, 6.25), ''), ('metal', c(48, 48.4, 5.6), ''), ('blanc_doux', texte('1000µF 35V', 2.5, .1).rotate((0, 0, 90)).translate((16.5, 36, 11.82)), ''), ('etain', fil([(15.3, 23.5, 5.6), (13, 21.6, 5), (6.6, 20.4, 2.6)], .4, 8), ''), ('etain', fil([(17.7, 23.5, 5.6), (16, 20.6, 7), (2, 21, 5), (-4.6, 20.4, 2.6)], .4, 8), '')]
    L += [('blanc', bt(0, -19.6, z, 11, 4.2, 2.8, .3)-bt(0, -20.8, z+.6, 9.6, 3, 1.6), '')]+[('or', bt(-4.2+1.2*q, -19.6, z+.7, .35, 3.4, .35), '') for q in range(8)]
    L += [('blanc_doux', tx('45A 4IN1', 1.5, 0, 0, z+.0, ep=.05), '')]; return L
def pack(nom=True):
    r = 10.7; L = [('gaine', union([hull([cyl((-35.4+e, a*r, b*r), (35.4-e, a*r, b*r), r+.15-(.8-e), n=56) for e in (0, .8)]) for a in (-1, 1) for b in (-1, 1)]+[boite(-34.8, 34.8, -r, r, -r*1.72, r*1.72), boite(-34.8, 34.8, -r*1.72, r*1.72, -r, r)]), '')]
    L += [('orange', bt(0, 0, 21.45, 54, 25, .35, 1.5), ''), ('blanc', tx('4000 mAh', 6.6, 0, 3.6, 21.8, ep=.1), ''), ('blanc', tx('Li-ion 4S · 14,4 V', 3.4, 0, -5.4, 21.8, ep=.1), '')]
    for y, m in ((-4.4, 'rouge'), (4.4, 'noir')): L.append((m, fil([(-34.8, y, 15), (-39, y, 17), (-41.5, y*.95, 23), (-46, y*.82, 26.6)], 1.9, 18), ''))
    X = []; xt60(X, (0, 0, 0), 0); L += [(m, s.rotate((0, 0, 180)).translate((-56.5, 0, 26.6)), g) for m, s, g in X]
    for i, m in enumerate(('noir', 'blanc_fil', 'bleu_fil', 'jaune_fil', 'rouge')): L.append((m, fil([(-34.8, 11+i*1.3, 10), (-41, 12+i*1.6, 10), (-47, 13+i*2.2, 14), (-49, 13+i*2.5, 21)], .7, 10), ''))
    L.append(('blanc', bt(-49, 18, 20, 5.6, 14.5, 9, .4)-bt(-49, 18, 23, 3.8, 12.6, 9), '')); return L
def batteries(): return [(m, s.translate((x, 0, 0)), g) for x in (-37, 37) for m, s, g in pack() if not (x > 0 and False)]
def moteur(D, H, kv, taille):
    """Groupes : '' fixe, 'cloche' (tourne et se soulève)."""
    R = D/2; hs = (4.6, H-6.2); L = [('alu_noir', cyl((0, 0, 0), (0, 0, 2.4), R*.74, n=72)-union([cyl((R*.57*np.cos(t), R*.57*np.sin(t), -1), (R*.57*np.cos(t), R*.57*np.sin(t), 4), 1.55, n=20) for t in np.arange(4)*np.pi/2+.4]), ''), ('alu_noir', cyl((0, 0, 0), (0, 0, hs[1]+1), R*.33, n=48), ''), ('metal', cyl((0, 0, hs[1]), (0, 0, hs[1]+1.4), R*.24, n=40), '')]
    nd = 12; rd = R-2.9; e0, e1 = hs
    for k in range(nd):
        a = 360/nd*k; ro = lambda m: m.rotate((0, 0, a)); L += [('acier', ro(bt((R*.33+rd)/2, 0, e0+.9, rd-R*.33, 2.0, e1-e0-1.8)), ''), ('acier', ro(cyl((0, 0, e0+.9), (0, 0, e1-.9), rd, n=96)-cyl((0, 0, 0), (0, 0, H), rd-1.0, n=96)) ^ ro(bt(rd, 0, 0, 8, 2*rd*np.sin(np.pi/nd)*.82, H)), '')]
        for q in range(7):                                  # spires de cuivre
            x = R*.33+1.2+(rd-2.4-R*.33-.6)*q/6; w = 1.55+.42*q/6*1.6; c = [(x, s*w, z) for s, z in ((-1, e0+.4), (1, e0+.4), (1, e1-.4), (-1, e1-.4))]; L.append(('cuivre', ro(union([hull([M.sphere(.42, 8).translate(c[i]), M.sphere(.42, 8).translate(c[(i+1) % 4])]) for i in range(4)])), ''))
    zb = 3.6; ht = H-1.0; f = cyl((0, 0, zb), (0, 0, ht-.8), R, n=120)+cyl((0, 0, ht-.8), (0, 0, ht), R, R-.8, n=120); f = f-cyl((0, 0, 0), (0, 0, ht-2.6), R-1.0, n=120)
    f = f-union([hull([cyl((r*np.cos(t+d), r*np.sin(t+d), 0), (r*np.cos(t+d), r*np.sin(t+d), H+3), q, n=20) for r, q, d in ((R*.42, 1.0, 0), (R*.74, 1.5, -.23), (R*.74, 1.5, .23))]) for t in np.arange(6)*np.pi/3])
    L += [('alu', f-cyl((0, 0, 0), (0, 0, zb+1.1), R+1, n=20) if False else f, 'cloche'), ('anneau', cyl((0, 0, zb+1.4), (0, 0, zb+2.6), R+.06, n=120)-cyl((0, 0, 0), (0, 0, H), R-.1, n=120), 'cloche'), ('alu', cyl((0, 0, ht-3), (0, 0, H), R*.36, n=60), 'cloche'), ('acier', cyl((0, 0, 1), (0, 0, H+12), 2.5, n=32), 'cloche')]
    for k in range(14): t = 360/14*k; L.append(('aimant', (cyl((0, 0, zb+.3), (0, 0, ht-3.2), R-1.02, n=120)-cyl((0, 0, 0), (0, 0, H), R-2.4, n=120)).__xor__(bt(R, 0, 0, 8, 2*R*np.sin(np.pi/14)*.84, H)).rotate((0, 0, t)), 'cloche'))
    w = CS.square((60, 40), True); s = texte(f'{taille}  {kv}KV', 1.9, 30).rotate((90, 0, 0)).translate((0, 0, (zb+ht)/2+.6)); L.append(('blanc_doux', (cyl((0, 0, 0), (0, 0, H), R+.05, n=120)-cyl((0, 0, 0), (0, 0, H), R-.2, n=120)) ^ s, 'cloche'))
    for i in (-1, 0, 1): L.append(('noir', fil([(i*2.3+R*.0, R*.62, 1.4), (i*2.3, R*.95, 1.3), (i*2.3, R*1.35, .3), (i*2.6, R*1.9, -3)], 1.0, 12), ''))
    L.append(('ecrou', cyl((0, 0, H+7), (0, 0, H+11.4), 4.3, n=6)+cyl((0, 0, H+6.6), (0, 0, H+7.2), 4.6, n=40), 'cloche')); return L
def servo():
    """MG90S : axe de sortie vers +z, à l'origine ; sommet du boîtier à z = 0."""
    x0, x1 = -5.9, 16.9; c = 5.5; L = [('servo', doux(c, 0, -22.5, 22.8, 12.2, 5.2, .6), ''), ('servo', doux(c, 0, -17.2, 22.8, 12.2, 11.8, .5), ''), ('servo', doux(c, 0, -5.3, 22.8, 12.2, 5.3, .6), ''), ('servo', bt(c, 0, -7.2, 32.2, 12.2, 2.4, .8)-union([cyl((c+s*13.9, 0, -9), (c+s*13.9, 0, 0), 1.1, n=20) for s in (-1, 1)]), ''), ('servo', cyl((0, 0, -1), (0, 0, 3.4), 5.9, n=56), ''), ('servo', cyl((8.2, 0, -1), (8.2, 0, 3.4), 2.7, n=40), ''), ('servo', bt(4, 0, -1, 8, 4.6, 4.4), '')]
    L += [('metal', cyl((c+a*10, b*4.9, .02), (c+a*10, b*4.9, .3), 1.05, n=20), '') for a in (-1, 1) for b in (-1, 1)]
    dents = CS([[((2.35 if k % 2 else 2.0)*np.cos(k*np.pi/21), (2.35 if k % 2 else 2.0)*np.sin(k*np.pi/21)) for k in range(42)]]).extrude(3.6).translate((0, 0, 3.4)); L.append(('laiton', dents, 'bras'))
    L += [('blanc', (hull([cyl((0, 0, 4.6), (0, 0, 6.3), 3.6, n=40), cyl((17, 0, 4.6), (17, 0, 6.3), 2.0, n=30)])+cyl((0, 0, 3.6), (0, 0, 7.9), 3.6, n=40))-union([cyl((x, 0, 0), (x, 0, 9), .55, n=14) for x in (7, 9.6, 12.2, 14.8, 17)])-cyl((0, 0, 7), (0, 0, 9), 2.2, n=24), 'bras'), ('metal', cyl((0, 0, 7), (0, 0, 7.7), 1.9, n=24)-bt(0, 0, 7.4, .5, 3, 1)-bt(0, 0, 7.4, 3, .5, 1), 'bras')]
    L += [('noir', bt(c, -6.12, -16.6, 17, .12, 9.6).translate((0, 0, 0)), ''), ('blanc', texte('MG90S', 3.7, .12).rotate((90, 0, 0)).translate((c, -6.18, -10.6)), ''), ('or', texte('METAL GEAR', 1.8, .12).rotate((90, 0, 0)).translate((c, -6.18, -14.2)), '')]
    for i, m in enumerate(('marron', 'rouge', 'orange')): y = (i-1)*1.3; L.append((m, fil([(-5.4, y, -20), (-10, y, -20.4), (-18, y, -19), (-28, y, -22), (-38, y, -21)], .66, 10), ''))
    L.append(('noir', bt(-44.6, 0, -22.4, 14, 7.6, 2.6, .3), '')); return L
def optique():
    """Vu par en dessous dans l'avion : ici les objectifs regardent vers +z."""
    L = [('noir_mat', doux(0, 0, 0, 33.2, 20.8, 12.2, 1.2), ''), ('puce', bt(0, 0, 12.1, 30.6, 18.2, .7, 1.), '')]; z = 12.8
    L += [('noir_mat', cyl((-8, 0, z-.5), (-8, 0, z+2.6), 5.6, n=64)-cyl((-8, 0, z+.8), (-8, 0, z+3), 4.6, 4.9, n=64), ''), ('alu_noir', cyl((-8, 0, z-.4), (-8, 0, z+1.3), 4.7, n=64)-cyl((-8, 0, z-.2), (-8, 0, z+3), 3.2, 4.1, n=64), ''), ('verre', M.sphere(5.4, 72).scale((1, 1, .8)).translate((-8, 0, z-3.1)) ^ cyl((-8, 0, z-.4), (-8, 0, z+4), 3.4, n=64), '')]
    for y, m in ((4.6, 'verre_rouge'), (-4.6, 'verre')): L += [('noir_mat', cyl((8, y, z-.4), (8, y, z+1.7), 3.9, n=56)-cyl((8, y, z+.3), (8, y, z+3), 2.9, n=56), ''), (m, M.sphere(4., 56).scale((1, 1, .7)).translate((8, y, z-1.5)) ^ cyl((8, y, z-.3), (8, y, z+3), 2.95, n=56), '')]
    L += [('blanc_doux', tx('MTF-01P', 1.8, -.4, -7.6, z+.0), ''), ('blanc_doux', tx('FLOW', 1.1, -8, 7.2, z), '')]; L.append(('blanc', bt(-16.9, 0, 4, 2.4, 7.4, 4.2, .2)-bt(-17.8, 0, 4.7, 2, 6, 2.8), ''))
    for i, m in enumerate(('rouge', 'noir', 'jaune_fil', 'blanc_fil')): y = -2.25+1.5*i; L.append((m, fil([(-17, y, 6), (-20, y, 6), (-27, y*1.1, 4.4), (-36, y*1.2+3, 2)], .55, 10), ''))
    return L
def pico():
    """Raspberry Pi Pico 2, USB vers -x."""
    L = []; Y = [-24.13+2.54*k for k in range(20)]; T = [(x, s*8.89) for x in Y for s in (-1, 1)]; plaque(L, 'pcb', 51, 21, 1., T, r=.6, rt=.5, anneau=.42); z = 1.0
    L += [('or', bt(x, s*10.05, -.05, 1.6, 1.0, 1.1), '') for x in Y for s in (-1, 1)]+[('etain', cyl((x, s*8.89, .6), (x, s*8.89, 2.1), .92, .38, n=16), '') for x in Y for s in (-1, 1)]
    L += [('or', cyl((a*23.4, b*5.7, z), (a*23.4, b*5.7, z+.05), 1.75, n=30)-cyl((a*23.4, b*5.7, 0), (a*23.4, b*5.7, 3), 1.05, n=24), '') for a in (-1, 1) for b in (-1, 1)]
    L += [('metal', doux(-23.9, 0, z, 5.7, 7.6, 2.6, .35)-bt(-26.6, 0, z+.45, 3, 6.6, 1.75), ''), ('puce', bt(-25.2, 0, z+1.1, 2.4, 5, .55), ''), ('metal', bt(-22, 0, z, 3, 9.4, .25), '')]
    puce(L, 3.4, 0, z, 7, 7, .85, 15); L += [('blanc_doux', tx('RP2350A', .98, 3.4, .5, z+.9, ep=.03), ''), ('blanc_doux', tx('Raspberry Pi', .72, 3.4, 1.9, z+.9, ep=.03), ''), ('blanc_doux', tx('24/38 A2', .7, 3.4, -.9, z+.9, ep=.03), '')]
    puce(L, -4.4, -4.6, z, 3, 2.2, .6, 4, cotes='y'); puce(L, -13.6, 3.4, z, 3, 3, .8, 4); L += [('metal', doux(-9.2, 3.8, z, 3.3, 3.3, 1.5, .3), ''), ('puce', bt(-9.2, 3.8, z+.2, 2.8, 2.8, 1.32, .5), ''), ('metal', doux(11, -4.4, z, 3.2, 2.5, .8, .2), '')]
    L += [('metal', bt(-14.2, -3.6, z, 4.4, 3.5, 1.2, .3), ''), ('blanc', cyl((-14.2, -3.6, z+1), (-14.2, -3.6, z+1.9), 1.15, n=32), ''), ('led', bt(-18.6, 6.2, z, 1.7, .9, .7), ''), ('blanc', tx('BOOTSEL', .95, -14.2, -.7, z), '')]
    cms(L, [(-1.6, 5.2), (0, 5.2), (1.6, 5.2), (3.2, 5.2), (4.8, 5.2), (6.4, 5.2), (-1.8, 3), (-1.8, 1.4), (-1.8, -.2), (-1.8, -1.8), (8.8, 3), (8.8, 1.4), (8.8, -.2), (8.8, -1.8), (3, -5.2), (4.6, -5.2), (6.2, -5.2), (7.8, -5.2), (-17.8, 3.2), (-17.8, 1.6), (-10.6, .6), (-8.6, .6), (-6.6, .6), (-9, -4.6), (-9, -3)], z, 1.)
    L += [('or', cyl((22.4, y, z), (22.4, y, z+.08), .85, n=20), '') for y in (-2.54, 0, 2.54)]+[('blanc', tx('Raspberry Pi Pico 2', 1.12, 16.6, 0, z, 90, .05), '')]; return L
def gyro():
    L = []; T = [(-8.89+2.54*k, -6.) for k in range(8)]; plaque(L, 'pcb_bleu', 21.5, 15.6, 1.2, T, r=1., rt=.5, anneau=.42); z = 1.2; broches(L, T, -5.6, 2.6)
    puce(L, 0, 1.6, z, 3, 2.5, .91, 4); L.append(('blanc_doux', tx('I426P', .62, 0, 1.6, z+.96, ep=.03), '')); puce(L, -7, 3.2, z, 2.9, 1.6, 1.0, 3, cotes='y'); cms(L, [(-3.8, 3.4), (-3.8, 1.8), (-3.8, .2), (3.6, 3.4), (3.6, 1.8), (3.6, .2), (-7, .4), (-7, 6.2)], z, 1.2)
    fl = lambda a: (bt(1.4, 0, 0, 2.8, .28, .05)+CS([[(2.4, -.6), (3.8, 0), (2.4, .6)]]).extrude(.05)).rotate((0, 0, a)).translate((6.3, .8, z)); L += [('blanc', fl(0), ''), ('blanc', fl(90), ''), ('blanc', tx('X', 1.1, 10., -.9, z), ''), ('blanc', tx('Y', 1.1, 7.9, 4.2, z), ''), ('blanc', tx('ICM-42688-P', 1.25, 1.2, 6.6, z), '')]+[('blanc', tx(s, .62, x, -3.9, z), '') for (x, _), s in zip(T, ('3V3', 'GND', 'SCL', 'SDA', 'SDO', 'CS', 'IN1', 'IN2'))]; return L
def baro():
    L = []; T = [(-6.35+2.54*k, -4.2) for k in range(6)]; plaque(L, 'pcb_violet', 15.4, 11.6, 1.2, T, r=.8, rt=.5, anneau=.42); z = 1.2; broches(L, T, -5.6, 2.6)
    L += [('metal', doux(-1.6, 2., z, 2.5, 2., .95, .16)-cyl((-2.2, 2.4, z+.5), (-2.2, 2.4, z+2), .17, n=14), ''), ('puce', bt(-1.6, 2., z, 2.56, 2.06, .28), '')]; cms(L, [(1.6, 3), (1.6, 1.4), (3.4, 3), (3.4, 1.4), (-4.4, 2.8), (-4.4, 1.2)], z, 1.1); L += [('or', cyl((6., 4, z), (6, 4, z+.05), 1.5, n=24)-cyl((6, 4, 0), (6, 4, 3), 1.0, n=20), ''), ('blanc', tx('BMP280', 1.1, 5.4, 1.2, z)[0] if False else tx('BMP280', 1.0, -1.6, 4.7, z), '')]+[('blanc', tx(s, .62, x, -2.3, z), '') for (x, _), s in zip(T, ('VCC', 'GND', 'SCL', 'SDA', 'CSB', 'SDO'))]; return L
def support():
    """Plaque à trous 70 x 50 qui porte le Pico, le gyro et le baromètre."""
    L = []; T = [(-33.02+2.54*i, -22.86+2.54*j) for i in range(27) for j in range(19)]; plaque(L, 'pcb', 70, 50, 1.6, T, r=1.5, rt=.5, anneau=.42, mat_a='etain'); L += [('blanc', tx('AVANT', 2.6, -30.3, 0, 1.6, 90)[0] if False else tx('AVANT', 2.2, -33.9+.6, 0, 1.6, 90), '')]
    G = lambda P, dx, dy, z: [L.append((m, s.translate((dx, dy, z)), g)) for m, s, g in P]; G(pico(), 0, 11.5, 10.4)
    for s in (-1, 1):
        for k in range(20): x = -24.13+2.54*k; L += [('or', bt(x, 11.5+s*8.89, 1.4, .64, .64, 9.6), ''), ('noir', bt(x, 11.5+s*8.89, 7.8, 2.5, 2.5, 2.5, .3), '')]
        L.append(('noir', bt(0, 11.5+s*8.89, 1.6, 51, 2.5, 6.2), ''))
    G(gyro(), -15.5, -13.2, 7.2); G(baro(), 13.5, -13.6, 7.2)
    for a, b, m in (((-20, -5.), (-22, 1.8), 'jaune_fil'), ((-12, -5), (-14, 1.8), 'bleu_fil'), ((-9, -5), (-11.5, 1.8), 'vert_fil'), ((10, -6), (6, 1.8), 'blanc_fil'), ((14, -6), (9, 1.8), 'jaune_fil')): L.append((m, fil([(*a, 1.7), (a[0], a[1]+1, 3.2), ((a[0]+b[0])/2, (a[1]+b[1])/2, 3.6), (b[0], b[1]-1, 3.2), (*b, 1.7)], .5, 10), ''))
    return L
def bec():
    L = [('gaine', doux(0, 0, 0, 34, 17, 7.2, 1.6), ''), ('orange', bt(0, 0, 7.1, 25, 11.5, .25, .8), ''), ('blanc', tx('UBEC 5V 3A', 2.3, 0, 1.6, 7.35, ep=.08), ''), ('blanc', tx('IN 2-6S', 1.9, 0, -2.7, 7.35, ep=.08), '')]
    for s, X in ((-1, (('rouge', -3), ('noir', 3))), (1, (('rouge', -2), ('noir', 2)))):
        for m, y in X: L.append((m, fil([(s*16, y, 3.6), (s*22, y, 4.2), (s*31, y*.8, 2.4), (s*41, y*.7, 3.2)], 1.25 if s < 0 else .9, 14), ''))
    th = np.linspace(0, 2*np.pi, 48, endpoint=False); L += [('ferrite', cyl((24, 0, 3.4), (30, 0, 3.4), 5.4, n=48)-cyl((20, 0, 3.4), (33, 0, 3.4), 3.2, n=40), ''), ('noir', bt(47, 0, 1.6, 13, 7.6, 2.7, .3), '')]; return L
def recepteur():
    L = []; plaque(L, 'pcb_noir', 18, 12, 1., [(-8., y) for y in (-3.8, -1.27, 1.27, 3.8)], r=.7, rt=.5, anneau=.45); z = 1.; puce(L, -1.6, 0, z, 5, 5, .85, 8, 'ESP8285', ht=.8); puce(L, 4.6, 1.8, z, 4, 4, .8, 6, 'SX1280', ht=.72); L += [('metal', doux(4.4, -3.4, z, 2.5, 2., .8, .15), ''), ('blanc', cyl((-5.4, 4.2, z), (-5.4, 4.2, z+.9), .8, n=20), ''), ('led', bt(-5.4, -4.2, z, 1.5, .8, .6), ''), ('blanc', tx('ELRS 2.4G', .95, .4, 5., z), '')]; cms(L, [(-5.4, 1.6), (-5.4, 0), (-5.4, -1.6), (1.6, 4), (1.6, -3.9), (.2, -3.9), (-1.2, -3.9), (-2.6, -3.9), (7.8, 2.4), (7.8, .9)], z, 1.)
    L += [('or', cyl((7.6, -3.6, z), (7.6, -3.6, z+1.1), 1.05, n=28), ''), ('metal', cyl((7.6, -3.6, z+.6), (7.6, -3.6, z+1.9), 1.5, n=32), ''), ('noir', fil([(7.6, -3.6, z+1.4), (11, -3.8, z+1.6), (18, -2, z+2.4), (26, 2, z+3.6), (32, 3, z+4)], .55, 12), ''), ('noir', cyl((32, -11, z+4), (32, 17, z+4), 1.35, n=24), ''), ('laiton', cyl((32, 17, z+4), (32, 20, z+4), .5, n=14), ''), ('laiton', cyl((32, -14, z+4), (32, -11, z+4), .5, n=14), '')]
    for (y, m) in zip((-3.8, -1.27, 1.27, 3.8), ('noir', 'rouge', 'jaune_fil', 'blanc_fil')): L += [('etain', M.sphere(.95, 16).scale((1, 1, .7)).translate((-8, y, z)), ''), (m, fil([(-8.2, y, z+.4), (-11, y, z+1), (-18, y*.8, z+.4), (-27, y*.7+2, z-1)], .6, 10), '')]
    return L
def gps():
    L = []; plaque(L, 'pcb', 25, 25, 1.2, r=1.2); z = 1.2; L += [('ceramique', doux(1.2, 0, z, 18.4, 18.4, 4.2, .4), ''), ('argent', bt(1.2, 0, z+4.18, 14.6, 14.6, .1, .8)-bt(8.6, 7.4, z+4, 2.6, 2.6, 1).rotate((0, 0, 0)), ''), ('etain', M.sphere(1.25, 24).scale((1, 1, .5)).translate((1.2, -1.8, z+4.25)), '')]
    puce(L, -10.4, 6.4, z, 3, 3, .9, 4); L += [('blanc', tx('QMC5883L', .8, -10.3, 3.8, z), ''), ('led', bt(-10.8, 1.6, z, 1.6, .8, .6), ''), ('blanc', bt(-10.4, -5.6, z, 3.8, 8.6, 3, .2)-bt(-11.6, -5.6, z+.7, 3, 7.4, 1.8), ''), ('metal', bt(1, 0, -2.4, 16, 14, 2.4, .4), ''), ('blanc', tx('M10 GPS', 1.2, 2, 10.8, z), ''), ('blanc', tx('▲ AVANT', 1.1, 2, -11, z)[0] if False else tx('GNSS', 1.1, 2, -10.9, z), '')]; cms(L, [(-10.4, 9.9), (-8.4, 9.9)], z, 1.1)
    for i, m in enumerate(('rouge', 'noir', 'jaune_fil', 'vert_fil', 'bleu_fil', 'blanc_fil')): y = -8.7+1.25*i; L.append((m, fil([(-11.4, y, z+1.6), (-15, y, z+1.6), (-22, y*.8, z+.2), (-31, y*.7-2, z-1.4)], .52, 10), ''))
    return L
def esc1():
    L = [('gaine', doux(0, 0, 0, 42, 20, 6.6, 1.3), ''), ('orange', bt(-1, 0, 6.5, 30, 14, .25, .8), ''), ('blanc', tx('45A', 4.6, -8, 0, 6.75, ep=.08), ''), ('blanc', tx('BLHeli_S', 1.7, 6.5, 2.4, 6.75, ep=.08), ''), ('blanc', tx('2-6S DShot', 1.45, 6.5, -2.6, 6.75, ep=.08), '')]
    for m, y in (('rouge', -5), ('noir', 5)): L.append((m, fil([(-20, y, 3.4), (-26, y, 3.8), (-36, y*.8, 2), (-47, y*.72, 2.6)], 1.8, 18), ''))
    for y in (-6, 0, 6): L += [('noir', fil([(20, y, 3.4), (26, y, 3.6), (33, y*1.05, 2.8), (39, y*1.1, 3)], 1.5, 16), ''), ('gaine', cyl((38, y*1.1, 3), (45, y*1.1, 3), 2.0, n=24), ''), ('or', cyl((45, y*1.1, 3), (52, y*1.1, 3), 1.6, n=24)-cyl((49, y*1.1, 3), (53, y*1.1, 3), 1.0, n=20), '')]
    for y, m in ((-.7, 'blanc_fil'), (.7, 'noir')): L.append((m, fil([(-20, y, 5.2), (-25, y, 6), (-33, y+4, 8), (-42, y+12, 7)], .55, 10), ''))
    return L
def grouper(L):
    G = {}
    for m, s, g in L: v, t = tri(s); G.setdefault((m, g), []).append((v, t))
    out = []
    for (m, g), X in G.items(): n = np.cumsum([0]+[len(v) for v, _ in X]); out.append(dict(mat=m, sous=g, v=np.vstack([v for v, _ in X]).astype('f4'), t=np.vstack([t+k for (_, t), k in zip(X, n)]).astype('i4')))
    return out
if __name__ == '__main__':
    D = pickle.load(open(sys.argv[1], 'rb')); c = lambda k: (D[k]['v'].min(0)+D[k]['v'].max(0))/2; base = lambda k: np.array([*c(k)[:2], D[k]['v'][:, 2].min()]); C = {}
    def met(nom, L, o, R=(0, 0, 0)): C[nom] = dict(pieces=grouper(L), o=np.array(o, float), R=R)
    met('pitot', pitot(), (-59, 0, 3)); met('esc4', esc4(), base('esc4'), (0, 0, -90)); met('batteries', batteries(), c('batterie')); met('optique', optique(), (222.8, 0, D['optique']['v'][:, 2].max()), (180, 0, 0)); met('support', support(), base('controleur')); met('bec', bec(), base('bec')); met('recepteur', recepteur(), base('recepteur')); met('gps', gps(), base('gps')+[0, 0, 1]); met('esc1', esc1(), base('esc1')); met('servo', servo(), (0, 0, 0))
    for g in ('AVD', 'AVG', 'ARD', 'ARG'): v = D['stator_'+g]['v']; met('moteur_'+g, moteur(28, 19.5, 2450, '2207') if g == 'AVD' else C['moteur_AVD'] and [], [*(v.min(0)+v.max(0))[:2]/2, v[:, 2].min()]); C['moteur_'+g]['pieces'] = C['moteur_AVD']['pieces']
    met('moteur_P', moteur(28, 28, 1400, '2216'), (F.X_CLOISON, 0, F.Z_PROP), (0, 90, 0))
    # silhouette vue de dessus, pour la petite carte de position
    S = CS()
    for k, d in D.items():
        if d['mat'] in ('coque', 'helice') and not d['grp'].startswith('h_') and k[:3] not in ('AV_', 'AR_'): m = maille(d['v'], d['t']) if False else None
    from assembler import assemblage
    O, _ = assemblage(); S = CS.batch_boolean([o['m'].project() for k, o in O.items() if k[0] in 'DG' and k[1:].isdigit() or k.split('_')[0] in ('elevon', 'derive', 'fuselage', 'bloc')], OP.Add).offset(1.2, m3.JoinType.Round).offset(-1.2, m3.JoinType.Round).simplify(.4); P = max(S.to_polygons(), key=len); T = [q for q in S.to_polygons() if len(q) > 40]
    pickle.dump(dict(C=C, silhouette=[np.asarray(q) for q in T]), open(sys.argv[2], 'wb')); print(len(C), 'composants', {k: sum(len(p['t']) for p in d['pieces']) for k, d in C.items()}, len(T), 'contours')

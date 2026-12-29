"""Composants du commerce, dessinés à leurs cotes réelles : contrôle d'encombrement et rendus."""
import numpy as np, forme as F
from solide import *
from cassette import Z_HELICE, H_MOTEUR, U_BARRE, Y_SERVO
import avion_cao as A
def helice(R, pas, pales, corde, r0=7., moyeu=(7., 7.)):
    """Hélice à droite (tourne en sens anti-horaire vue de dessus et pousse vers +z), milieu à z = 0."""
    s = (1-np.cos(np.linspace(0, np.pi, 14)))/2; out = [cyl((0, 0, -moyeu[1]/2), (0, 0, moyeu[1]/2), moyeu[0], n=40)]; S = []
    for q in np.linspace(0, 1, 22):
        r = r0*.7+(R-r0*.7)*q; b = np.arctan2(pas, 2*np.pi*max(r, r0)); b = min(b, np.radians(38)); c = corde*np.interp(q, [0, .12, .35, .7, .93, 1], [.55, .7, 1, .82, .5, .16]); e = np.interp(q, [0, .2, 1], [2.6, 1.5, .7])
        X = (.35-s)*c; h = e*2.2*np.sqrt(s+1e-4)*(1-s)+.12; cam = .06*c*4*s*(1-s)
        xx = np.concatenate([X, X[::-1][1:-1]]); zz = np.concatenate([cam+h/2, (cam-h/2)[::-1][1:-1]])
        th = np.radians(np.interp(q, [0, 1], [0, -9])); rad = np.array([np.cos(th), np.sin(th), 0]); tan = np.array([-np.sin(th), np.cos(th), 0])
        S.append(r*rad+np.outer(xx*np.cos(b)-zz*np.sin(b), tan)+np.outer(xx*np.sin(b)+zz*np.cos(b), [0, 0, 1]))
    p = loft(S); out += [p.rotate((0, 0, 360/pales*k)) for k in range(pales)]; return union(out)-cyl((0, 0, -20), (0, 0, 20), 2.5)
def moteur(D, H):
    """Base à z = 0 ; renvoie (stator fixe, cloche tournante, écrou)."""
    fixe = cyl((0, 0, 0), (0, 0, 2.6), D*.42)+cyl((0, 0, 0), (0, 0, H*.45), D*.3)
    c = cyl((0, 0, 3.2), (0, 0, H-1.2), D/2, n=72)-cyl((0, 0, 0), (0, 0, H-3.2), D/2-1.4)
    c = c-union([cyl((np.cos(t)*D*.31, np.sin(t)*D*.31, H-8), (np.cos(t)*D*.31, np.sin(t)*D*.31, H+3), D*.095, n=24) for t in np.arange(6)*np.pi/3])
    return fixe, c+cyl((0, 0, H-2), (0, 0, H+.1), 6), cyl((0, 0, H+7), (0, 0, H+12), 4.4, 3.6, n=6)
def servo(p, ax, haut):
    """Servo 9 g : p = sommet de l'arbre côté boîtier, ax = direction de l'arbre, haut = sens de la longueur."""
    z = np.array(ax, float); u = np.array(haut, float); v = np.cross(z, u); m = union([boite(-16.9, 5.9, -6.1, 6.1, -22.5, 0), boite(-21.7, 10.7, -6.1, 6.1, -6.6, -4.1), cyl((0, 0, -1), (0, 0, 4), 5.8), cyl((0, 0, 3), (0, 0, 7), 2.4)])
    return m.transform(np.column_stack([u, v, z, np.array(p, float)]))
def carte(x, y, z, a, b, c): return boite(x-a/2, x+a/2, y-b/2, y+b/2, z, z+c)
def accessoires(cs, tr):
    L = {}      # nom -> (solide, matière, groupe)
    f, c, e = moteur(29.5, 18.5); h5 = helice(F.R_HELICE, 114, 3, 15.5); h5g = h5.mirror((1, 0, 0))
    for n, k in cs.items():
        for s, cote in ((1, 'D'), (-1, 'G')):
            T = lambda m: m.translate((k.xf, s*k.yf, k.z0)); g = f'{n}{cote}'
            L[f'stator_{g}'] = (T(f), 'metal', g); L[f'cloche_{g}'] = (T(c+e), 'moteur', 'h_'+g)
            droite = g in ('AVD', 'ARG'); L[f'helice_{g}'] = (T((h5 if droite else h5g).translate((0, 0, H_MOTEUR))), 'helice', 'h_'+g)
            sv = servo((k.xf+U_BARRE+6, Y_SERVO, k.z_servo), (-1, 0, 0), (0, 0, 1)); L[f'servo_{g}'] = (sv if s > 0 else sv.mirror((0, 1, 0)), 'servo', g)
    fp, cp, ep = moteur(28, 28); P = lambda m: m.rotate((0, 90, 0)).translate((F.X_CLOISON, 0, F.Z_PROP))
    L['stator_P'] = (P(fp), 'metal', 'P'); hp = helice(F.R_PROP, 152, 3, 23, 9, (8, 9))
    L['cloche_P'] = (P(cp), 'moteur', 'h_P'); L['cone_P'] = (P(cyl((0, 0, 38.6), (0, 0, 60), 9.5, 2.5, n=48)), 'helice', 'h_P'); L['helice_P'] = (P(hp.rotate((180, 0, 0)).translate((0, 0, F.X_PROP-F.X_CLOISON))), 'helice', 'h_P')
    L['longeron_1'] = (cyl((A.XC, -250, A.Z1), (A.XC, 250, A.Z1), 5)-cyl((A.XC, -251, A.Z1), (A.XC, 251, A.Z1), 4), 'carbone', 'long')
    L['longeron_2'] = (cyl((F.X_LONG2, -500, A.Z2), (F.X_LONG2, 500, A.Z2), 3)-cyl((F.X_LONG2, -501, A.Z2), (F.X_LONG2, 501, A.Z2), 2), 'carbone', 'long')
    L['batterie'] = (union([boite(x, x+72, -22, 22, -11.5, 32.5) for x in (71, 145)]), 'batterie', 'elec')
    L['esc4'] = (carte(20, 0, -11, 42, 42, 6), 'carte', 'elec'); L['esc1'] = (carte(366, 6, -11, 45, 22, 7), 'carte', 'elec'); L['bec'] = (carte(330, -22, -11, 28, 20, 6), 'carte', 'elec')
    L['controleur'] = (carte(277, 0, 14, 70, 50, 1.6), 'pcb', 'elec'); L['pico'] = (carte(277, 8, 15.6, 51, 21, 3), 'puce', 'elec'); L['recepteur'] = (carte(330, 20, -11, 18, 12, 4), 'pcb', 'elec')
    L['pitot'] = (cyl((-125, 0, 3), (-26, 0, 3), 2.0, n=24), 'metal', 'nez')
    L['optique'] = (boite(206.2, 239.4, -10.4, 10.4, -32.0, -15.2), 'carte', 'elec'); L['gps'] = (carte(289.5, 0, 42.0, 25, 25, 8), 'pcb', 'elec')         # v2 : à 6 cm bord à bord des batteries et de l'ESC arrière (214 avant)
    for n, k in tr.items():
        u, t, w = k.servo_pos; m = k.avion(servo((u, t, w), (0, -1, 0), (1, 0, 0)))
        if n == 'nez': L['servo_train_nez'] = (m, 'servo', 'train')
        else: L['servo_train_D'] = (m, 'servo', 'train'); L['servo_train_G'] = (m.mirror((0, 1, 0)), 'servo', 'train')
    zb = float(F.z_surface(431, 395)[0]); sv = servo((436.5, 409.5, zb+6.2), (0, 1, 0), (1, 0, 0))
    a = np.array([436.5, A.Y_GUI, zb+6.2]); q = np.array([float(A.x_charniere(A.Y_GUI))+4, A.Y_GUI, float(F.z_surface(float(A.x_charniere(A.Y_GUI))+14, A.Y_GUI)[0])-13]); b = np.array([436.5, A.Y_GUI, q[2]])
    br = hull([cyl(a-[0, 1, 0], a+[0, 1, 0], 4), cyl(b-[0, 1, 0], b+[0, 1, 0], 2)]); tg = cyl(b, q, .8, n=12)
    for s, cote in ((1, 'D'), (-1, 'G')):
        for n, m, mt in (('servo_el_', sv, 'servo'), ('bras_el_', br, 'servo'), ('tige_el_', tg, 'metal')): L[n+cote] = (m if s > 0 else m.mirror((0, 1, 0)), mt, 'el'+cote)
    return L

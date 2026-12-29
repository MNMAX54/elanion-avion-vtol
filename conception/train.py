"""Train rentrant : trois jambes-lames. Repliée, chaque lame affleure la peau et bouche son propre logement.
Verrouillage au point mort : jambe sortie, le bras du servo et la tringle sont alignés, l'effort du sol ne force pas sur le servo.
Repère local : u = sens où la jambe se couche, t = axe d'articulation, w = haut ; origine sur l'axe."""
import numpy as np, forme as F
from solide import *
Z_SOL = -124.0
SUR = 4.0                      # degrés au-delà de la verticale : le poids plaque la jambe sur sa butée
EP, LARG, L_PIED, L_BOUT = 7.4, 7.0, 13.0, 15.0     # lame : épaisseur, demi-largeur, bord extérieur du pied, longueur du pied
C, A = 9.0, 9.0                # manivelle de la jambe, bras du servo
BETA = 135.0                   # angle de la manivelle, jambe rentrée
TM = (8.7, 10.9)               # plan de la manivelle et du bras
S = np.array([-26.0, 4.4])     # axe du servo (u, w)
def rot(p, a): c, s = np.cos(np.radians(a)), np.sin(np.radians(a)); return np.array([c*p[0]-s*p[1], s*p[0]+c*p[1]])
B0 = rot((C, 0), BETA); B1 = rot(B0, -(90+SUR)); L_TRINGLE = np.linalg.norm(B1-S)-A
def angle_servo(phi):
    """Angle du bras (deg) pour une jambe tournée de phi (0 rentrée, 90+SUR sortie)."""
    d = rot(B0, -phi)-S; D = np.linalg.norm(d); return np.degrees(np.arctan2(d[1], d[0])+np.arccos(np.clip((A*A+D*D-L_TRINGLE**2)/(2*A*D), -1, 1)))
class Jambe:
    def __init__(s, nom):
        s.nom = nom; s.nez = nom == 'nez'; s.H = np.array([112., 0.]) if s.nez else np.array([497., 215.])
        s.z = float(s.peau0(0, 0))+4.3; s.L = (s.z-Z_SOL)/np.cos(np.radians(SUR))-1.6   # la semelle souple fait le reste
        s.construit()
    # passage local -> avion. nez : u = -x, t = +y. aile : u = +y, t = -x
    def xy(s, u, t): return (s.H[0]-u, s.H[1]+t) if s.nez else (s.H[0]-t, s.H[1]+u)
    def peau0(s, u, t): x, y = s.xy(np.asarray(u, float), np.asarray(t, float)); return F.z_peau(x, y)[0]
    def peau(s, u, t): return s.peau0(u, t)-s.z
    def avion(s, m):
        """Le repère (u, t, w) est direct pour l'aile, indirect pour le nez."""
        M_ = np.array([[-1, 0, 0, s.H[0]], [0, 1, 0, s.H[1]], [0, 0, 1, s.z]]) if s.nez else np.array([[0, -1, 0, s.H[0]], [1, 0, 0, s.H[1]], [0, 0, 1, s.z]])
        return m.transform(M_.astype(float))
    def plaque(s, u0, u1, t0, t1, bas, haut, n=30):
        U, V = np.meshgrid(np.linspace(u0, u1, n), np.linspace(t0, t1, 7), indexing='ij'); p = s.peau(U, V); f = lambda q: 0*p+q if np.isscalar(q) else p+q[0]
        return nappe(U, V, f(bas), f(haut))
    @staticmethod
    def tourne(m, phi): return m.rotate((0, phi, 0))       # u -> -w quand phi augmente
    def morceaux(s, j=0.):
        """Parties convexes de la jambe, dilatées de j."""
        at = lambda q, r, t0, t1: cyl((q[0], t0, q[1]), (q[0], t1, q[1]), r, n=28); O = (0, 0); fin = s.L+j+(1.6 if j else 0)      # la place de la semelle
        lame = s.plaque(3, fin, -LARG-j, LARG+j, (-j,), (EP+j,)); pied = s.plaque(s.L-L_BOUT-j, fin, -LARG-j, L_PIED+j, (-j,), (EP+j,), 8)
        noeud = hull([at(O, 4.25+j, -LARG-j, LARG+j), s.plaque(3, 12, -LARG-j, LARG+j, (-j,), (EP+j,), 5)]); man = hull([at(O, 4.25+j, LARG-1, TM[1]+j), at(B0, 2.3+j, TM[0]-j, TM[1]+j)])
        return [lame, pied, noeud, man]
    def construit(s):
        s.phi1 = 90+SUR; at = lambda q, r, t0, t1, n=24: cyl((q[0], t0, q[1]), (q[0], t1, q[1]), r, n=n)
        s.brute = union(s.morceaux())-at((0, 0), 1.6, -20, 20)-at(B0, .8, 0, 20, 16)
        ang = np.linspace(0, s.phi1, 17); large = s.morceaux(.45); s.balaye = union([hull([s.tourne(m, a), s.tourne(m, b)]) for m in large for a, b in zip(ang[:-1], ang[1:])])
        s.loge = union(large)                                # jambe rentrée, avec son jeu
        # berceau : bloc PETG qui porte l'axe, la butée et le servo ; il entre par-dessous
        haut = 15.1 if s.nez else 14.6; t1 = 38.0
        bloc = s.plaque(-48.6, 9, -11.5, t1, (0.,), haut); ts = TM[1]+3.9                       # sommet du boîtier du servo
        servo = boite(S[0]-17.3, S[0]+6.3, ts, ts+23.2, S[1]-6.35, haut+5)+boite(S[0]-22.1, S[0]+11.1, ts+3.6, ts+7.2, S[1]-6.35, haut+5)
        arbre = at(S, 6.4, TM[0]-2.4, ts+1)
        angs = np.linspace(0, s.phi1, 13); bras = []; pt = lambda th: S+A*np.array([np.cos(np.radians(th)), np.sin(np.radians(th))]); TH = [angle_servo(a) for a in angs]; s.course = (TH[0], TH[-1])
        for i in range(len(angs)-1):
            bras.append(hull([at(S, 4.6, TM[0]-2.2, TM[1]+.5), at(pt(TH[i]), 3.0, TM[0]-2.2, TM[1]+.5), at(pt(TH[i+1]), 3.0, TM[0]-2.2, TM[1]+.5)]))
            bras.append(hull([at(pt(TH[i]), 1.5, TM[0]-2.2, TM[1]+.5, 12), at(rot(B0, -angs[i]), 1.5, TM[0]-2.2, TM[1]+.5, 12), at(pt(TH[i+1]), 1.5, TM[0]-2.2, TM[1]+.5, 12), at(rot(B0, -angs[i+1]), 1.5, TM[0]-2.2, TM[1]+.5, 12)]))
        s.bloc = bloc; axe = at((0, 0), 1.55, -12, TM[1]+3)
        s.degage = union(bras); b = bloc-union([s.balaye, servo, arbre, axe, s.degage])
        s.berceau = max(b.decompose(), key=lambda c: c.volume())
        s.trou = s.plaque(-48.85, 9.25, -11.75, t1+.25, (-8.,), haut+.25)
        s.fil = np.array([S[0]-6, ts+18, haut-3])
        s.bras = (hull([at(S, 4.4, *TM), at(pt(TH[-1]), 2.3, *TM)])-at(S, 2.4, 0, 20)-at(pt(TH[-1]), .8, 0, 20, 16)-union([at(S+(pt(TH[-1])-S)*q, .6, 0, 20, 12) for q in (.72,)]))
        s.servo_pos = (S[0], ts, S[1])
        # semelle TPU : chausson au bout de la lame
        ext = s.plaque(s.L-9, s.L+1.6, -LARG, L_PIED, (0.,), (EP,), 5); s.semelle = ext-s.plaque(s.L-20, s.L, -LARG+1.6, L_PIED-1.6, (1.4,), (EP-1.4,), 5); s.lame = s.brute-s.plaque(s.L-9.2, s.L+9, -40, 40, (-20.,), (40.,), 5)+(s.plaque(s.L-12, s.L-.1, -LARG+1.75, L_PIED-1.75, (1.55,), (EP-1.55,), 5))
    def pose(s, m, k):
        """Pièce mobile (jambe, semelle) dans l'avion, k = 0 rentrée, 1 sortie."""
        return s.avion(s.tourne(m, s.phi1*k))
    def axe(s):
        """(point, direction, angle total) pour animer la jambe depuis sa position RENTRÉE, en coordonnées avion."""
        return np.array([s.H[0], s.H[1], s.z]), (np.array([0, -1., 0]) if s.nez else np.array([-1., 0, 0])), np.radians(s.phi1)
if __name__ == '__main__':
    for n in ('nez', 'aile'):
        j = Jambe(n); g = 1.27e-3
        print(n, 'axe z %.1f  L %.1f  tringle %.1f mm  servo %.0f -> %.0f deg' % (j.z, j.L, L_TRINGLE, *j.course), 'lame %.1f cm3 berceau %.1f cm3 semelle %.1f' % (j.lame.volume()/1e3, j.berceau.volume()/1e3, j.semelle.volume()/1e3), 'corps', len(j.lame.decompose()), len(j.berceau.decompose()), len(j.semelle.decompose()))
        for k in (0, .5, 1): b = j.pose(j.lame+j.semelle, k).bounding_box(); print('  k', k, [round(q) for q in b], 'berceau^jambe %.1f mm3' % (j.avion(j.berceau) ^ j.pose(j.lame, k)).volume())
        bb = j.avion(j.bloc).bounding_box(); print('  bloc', [round(q) for q in bb]); b2 = j.avion(j.loge).bounding_box(); print('  loge', [round(q) for q in b2])
        print('  effort : angle bras-tringle sorti', round(angle_servo(j.phi1)-np.degrees(np.arctan2(*(B1-S)[::-1])), 2))

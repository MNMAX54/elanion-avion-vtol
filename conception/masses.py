"""Bilan de masse, centrage et inerties. Masse imprimée ESTIMÉE (paroi + remplissage), à vérifier dans Bambu Studio."""
import sys, pickle, json, numpy as np, trimesh, forme as F
MAT = dict(LW=0.65, PETG=1.27, ASA=1.07, TPU=1.21)        # v2 : LW-ASA pour la coque, ASA pour ce qui porte les moteurs et la carte ; train et petites pièces mobiles en PETG
def reglage(k):
    if k.startswith('semelle'): return 'TPU', 2, .15
    if k.startswith('jambe'): return 'PETG', 3, .4
    if k.startswith(('biellette', 'guignol')) or 'barre' in k or 'bras' in k: return 'PETG', 2, .15
    if k.startswith('berceau'): return 'PETG', 2, .10
    if 'bague_bas' in k or k in ('bloc_moteur', 'platine'): return 'ASA', 2, .15 if k != 'bloc_moteur' else .08
    if k[3:4] in 'HB' and k[:2] in ('AV', 'AR') and k[2] == '_' or 'bague_haut' in k: return 'LW', 2, 1.
    if k.startswith('trappe'): return 'LW', 2, .1
    if k.startswith('fuselage'): return 'LW', 2, .05
    return 'LW', 1, .03
ACHATS = [('Moteur 2207 x4', 4, 31, ['stator_AVD', 'stator_AVG', 'stator_ARD', 'stator_ARG']), ('Helice 5" x4', 4, 4.6, ['helice_AVD', 'helice_AVG', 'helice_ARD', 'helice_ARG']),
 ('Moteur 2216', 1, 72, ['stator_P']), ('Helice 8"', 1, 10, ['helice_P']), ('ESC 4-en-1', 1, 16, ['esc4']), ('ESC 30 A', 1, 26, ['esc1']), ('BEC 5 V', 1, 10, ['bec']),
 ('Servo 9 g x4', 4, 10, ['servo_AVD', 'servo_AVG', 'servo_ARD', 'servo_ARG']), ('Servo MG90S x2', 2, 14, ['servo_el_D', 'servo_el_G']), ('Batteries Li-ion 4S 4000 x2', 1, 590, ['batterie']), ('Servos de train x3', 3, 14, ['servo_train_nez', 'servo_train_D', 'servo_train_G']), ('Capteur optique', 1, 8, ['optique']), ('GPS + boussole', 1, 9, ['gps']),
 ('Controleur + capteurs', 1, 24, ['controleur']), ('Recepteur', 1, 3, ['recepteur']), ('Longeron 10x8 (500 mm)', 1, 22, ['longeron_1']), ('Longerons 6x4 (2 x 500 mm)', 1, 27, ['longeron_2']), ('Pitot', 1, 6, ['pitot'])]
DIVERS = [('Cables, prises', 60, (230, 0, 0)), ('Colle, vis, aimants', 35, (290, 0, 0))]
def bilan(D):
    L = []; I = np.zeros((3, 3)); tot = {}
    def aj(m, c, J=None): L.append((m, np.array(c, float), np.zeros((3, 3)) if J is None else J))
    for k, d in D.items():
        if d.get('achat'): continue
        mat, np_, inf = reglage(k); peau = min(d['vol'], d['aire']*.045*np_); m = MAT[mat]*(peau+(d['vol']-peau)*inf); d['masse'] = m; tot[mat] = tot.get(mat, 0)+m
        t = trimesh.Trimesh(d['v'], d['t'], process=False); t.density = m/abs(t.volume); aj(m, t.center_mass, t.moment_inertia)
    for n, q, m, P in ACHATS:
        for p in P:
            v = D[p]['v']; c = (v.min(0)+v.max(0))/2; J = np.zeros((3, 3))
            if 'longeron' in p: l = np.ptp(v[:, 1]); J = np.diag([1, 0, 1])*m*l*l/12
            aj(m, c, J)
    for n, m, c in DIVERS: aj(m, c)
    M = sum(l[0] for l in L); G = sum(l[0]*l[1] for l in L)/M
    for m, c, J in L: r = c-G; I += J+m*(r@r*np.eye(3)-np.outer(r, r))
    return M, G, I*1e-9, tot
if __name__ == '__main__':
    D = pickle.load(open(sys.argv[1], 'rb')); M, G, I, tot = bilan(D)
    g = {}
    for k, d in D.items():
        if 'masse' in d: q = 'cassettes' if k[2:3] == '_' and k[:2] in ('AV', 'AR') else k.split('_')[0].rstrip('0123456789'); g[q] = g.get(q, 0)+d['masse']
    print({k: round(v) for k, v in g.items()}, 'par matiere', {k: round(v) for k, v in tot.items()})
    ach = sum(q*m for _, q, m, _ in ACHATS)+sum(d[1] for d in DIVERS)
    print('imprime %.0f g + composants %.0f g = %.0f g' % (sum(tot.values()), ach, M)); print('centre de gravite', G.round(1), 'cible x =', F.X_CG)
    mb = 590; print('batterie a deplacer de %.0f mm' % ((F.X_CG-G[0])*M/mb)); print('inerties kg.m2 roulis %.4f tangage %.4f lacet %.4f  xz %.5f' % (I[0, 0], I[1, 1], I[2, 2], I[0, 2]))
    json.dump(dict(masse=M/1000, cg=G.tolist(), I=[I[0, 0], I[1, 1], I[2, 2]], imprime=sum(tot.values()), achats=ach, par_matiere=tot), open('masses.json', 'w'), indent=1)

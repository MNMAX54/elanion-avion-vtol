"""Construit l'avion complet et le met en cache (maillages numpy) pour les contrôles, rendus et la page."""
import sys, pickle, numpy as np, avion_cao as A, accessoires as X, forme as F
from solide import *
def assemblage():
    P, cs, tr = A.pieces(); O = {}
    centre = {'fuselage_avant', 'fuselage_arriere', 'trappe_avant', 'trappe_arriere', 'bloc_moteur', 'jambe_nez', 'semelle_nez', 'berceau_nez', 'biellette_nez', 'platine'}
    for k, m in P.items():
        if k in centre: O[k] = dict(m=m, mat='coque' if 'semelle' not in k else 'noir', grp='train' if k.endswith('_nez') else 'centre'); continue
        if k == 'derive_g': continue
        t = k[:2] if k[:2] in ('AV', 'AR') and k[2] == '_' else None
        for s, c in ((1, 'D'), (-1, 'G')):
            n = (k[0].replace('D', c)+k[1:]) if k[0] == 'D' and k[1:].isdigit() else k+'_'+c
            O[n] = dict(m=m if s > 0 else (P['derive_g'] if k == 'derive' else m).mirror((0, 1, 0)), mat='coque', grp=(t+c) if t else 'aile'+c)
            if 'semelle' in k: O[n]['mat'] = 'noir'
            if k.endswith('_aile'): O[n]['grp'] = 'train'
    for c in cs.values():
        for l in c.lam:
            for s, q in ((1, 'D'), (-1, 'G')):
                p, d = l['p']+np.array([c.xf, c.yf, 0]), l['d'].copy(); sg = 1
                if s < 0: p = p*[1, -1, 1]; d = d*[1, -1, 1]; sg = -1
                O[f"{c.nom}_{'H' if l['f'] > 0 else 'B'}{l['i']+1}_{q}"]['axe'] = (p, d, sg)
    for n, j in tr.items():                                 # la jambe et sa semelle tournent ; k = 0 rentrée, 1 sortie
        p, d, a = j.axe()
        for q in ('jambe', 'semelle'):
            if n == 'nez': O[q+'_nez']['jambe'] = (p, d, a)
            else: O[q+'_aile_D']['jambe'] = (p, d, a); O[q+'_aile_G']['jambe'] = (p*[1, -1, 1], d*[1, -1, 1], -a)
    for k, (m, mat, g) in X.accessoires(cs, tr).items(): O[k] = dict(m=m, mat=mat, grp=g, achat=True)
    return O, cs
if __name__ == '__main__':
    O, cs = assemblage(); D = {}
    for k, o in O.items():
        v, t = tri(o['m']); D[k] = dict(v=v.astype('f4'), t=t.astype('i4'), vol=o['m'].volume()/1e3, aire=o['m'].surface_area()/100, **{q: o[q] for q in o if q != 'm'})
    pickle.dump(D, open(sys.argv[1], 'wb')); print(len(D), 'pièces', sum(len(d['t']) for d in D.values()), 'triangles')

"""Modèle allégé pour la page (positions 16 bits, normales 8 bits) + programme de vol WebAssembly, en fichiers .js chargeables sans serveur."""
import sys, json, base64, numpy as np, assembler, forme as F, avion_cao as A
from solide import *
NOMS = dict(fuselage_avant='Fuselage avant', fuselage_arriere='Fuselage arrière', trappe_avant='Trappe batterie', trappe_arriere='Trappe électronique', bloc_moteur='Bloc moteur arrière', platine='Support du contrôleur', batterie='2 batteries Li-ion 4S 4000 mAh', optique='Capteur optique et laser', gps='GPS et boussole', jambe_nez='Pied avant', semelle_nez='Semelle avant', berceau_nez='Berceau du pied avant', biellette_nez='Bras du servo de train', servo_train_nez='Servo du pied avant', controleur='Contrôleur de vol', pico='Raspberry Pi Pico 2', esc4='ESC 4-en-1 (sustentation)', esc1='ESC propulsion', bec='Régulateur 5 V', recepteur='Récepteur radio', longeron_1='Longeron principal 10 mm', longeron_2='Longeron arrière 6 mm', pitot='Tube de Pitot', stator_P='Moteur 2216', cloche_P='Moteur 2216', helice_P='Hélice 8 x 6 tripale', cone_P='Cône')
def nom(k):
    if k in NOMS: return NOMS[k]
    c = {'D': ' droit', 'G': ' gauche'}.get(k[-1], ''); b = k.split('_')
    if k[0] in 'DG' and k[1:].isdigit(): return f'Aile {k}'
    if b[0] in ('AV', 'AR') and len(b) > 1:
        q = f"{'avant' if b[0] == 'AV' else 'arrière'}{c}"; return {'bague': 'Conduit '+('haut' if 'haut' in k else 'bas'), 'barre': 'Barre de volets', 'bras': 'Bras de servo'}.get(b[1], 'Lamelle de volet '+b[1])+', '+q
    t = {'stator': 'Moteur 2207', 'cloche': 'Moteur 2207', 'helice': 'Hélice 5 pouces', 'servo': 'Servo', 'bras': 'Bras d\'élevon', 'tige': 'Tringle d\'élevon', 'elevon': 'Élevon', 'derive': 'Dérive', 'guignol': 'Guignol', 'jambe': 'Pied arrière', 'semelle': 'Semelle arrière', 'berceau': 'Berceau du pied arrière', 'biellette': 'Bras du servo de train'}
    if k.startswith('servo_train'): return 'Servo du pied arrière'+c
    if b[0] in ('derive', 'semelle', 'tige'): c = c.replace('droit', 'droite')
    return t.get(b[0], k)+('' if b[0] in ('stator', 'cloche', 'helice', 'servo') else c)
def ecart(k, o, c):
    """Déplacement (mm) dans la vue éclatée."""
    s = 1 if c[1] > 0 else -1; g = o['grp']; b = k.split('_')[0]; av = -1 if 'AV' in g else 1
    if k[0] in 'DG' and k[1:].isdigit(): n = int(k[1:]); return [(-45 if n in (1, 3, 5) else 45) if n < 7 else 0, s*{1: 90, 2: 90, 3: 200, 4: 200, 5: 310, 6: 310, 7: 420}[n], 0]
    if b in ('elevon', 'guignol'): return [140, s*350, 0]
    if '_el_' in k: return [45, s*310, -90]
    if b == 'derive': return [60, s*200, 150]
    if g[-3:] in ('AVD', 'AVG', 'ARD', 'ARG'): return [av*40, s*145, 340 if ('_H' in k) else 220 if 'bague_haut' in k else 165 if b == 'helice' else 140 if b in ('stator', 'cloche') else 110 if 'bague_bas' in k or b == 'servo' or 'bras' in k else 30]
    if b in ('jambe', 'semelle', 'berceau', 'biellette') or 'servo_train' in k: return [-20 if 'nez' in k else 45, 0 if 'nez' in k else s*250, {'berceau': -120, 'biellette': -160, 'jambe': -210, 'semelle': -235}.get(b, -70)]
    if k == 'optique': return [20, 0, -110]
    if b == 'trappe': return [0, 0, 260]
    if g == 'elec' or k == 'platine': return [-20 if k == 'batterie' else 0, 0, 130 if k != 'platine' else 115]
    if k == 'bloc_moteur': return [90, 0, 0]
    if g in ('P', 'h_P'): return [250 if b in ('helice', 'cone') else 180, 0, 0]
    if k == 'pitot': return [-70, 0, 0]
    if g == 'long': return [0, 0, -110]
    return [0, 0, 0]
def normales(v, t, pli=np.cos(np.radians(28))):
    p = v[t]; n = np.cross(p[:, 1]-p[:, 0], p[:, 2]-p[:, 0]); a = np.linalg.norm(n, axis=1, keepdims=True); u = n/np.maximum(a, 1e-12); L = [[] for _ in v]
    for f, q in enumerate(t):
        for i in q: L[i].append(f)
    V, N, I, vu = [], [], np.zeros_like(t), {}
    for f, q in enumerate(t):
        for j, i in enumerate(q):
            G = np.array(L[i]); G = G[u[G]@u[f] > pli]; m = n[G].sum(0); m = m/max(np.linalg.norm(m), 1e-12); k = (int(i), *np.round(m*40).astype(int))
            if k not in vu: vu[k] = len(V); V.append(v[i]); N.append(m)
            I[f, j] = vu[k]
    return np.array(V), np.array(N), I
O, cs = assembler.assemblage(); P, B, off, nt = [], [], 0, 0
for k, o in O.items():
    m = o['m'].simplify(.22 if k[:2] in ('AV', 'AR') and k[2] == '_' else .30); v, t = tri(m); c = (v.min(0)+v.max(0))/2; V, N, I = normales(v, t); lo = V.min(0); e = np.maximum(V.max(0)-lo, 1e-3)
    q = np.round((V-lo)/e*65535).astype('<u2').tobytes(); n = np.round(N*127).astype('i1').tobytes(); i = I.astype('<u2' if len(V) < 65536 else '<u4').tobytes()
    q += b'\0'*(-len(q) % 4); n += b'\0'*(-len(n) % 4); i += b'\0'*(-len(i) % 4); d = dict(n=k, t=nom(k), m=o['mat'], g=o['grp'], a=int(o.get('achat', False)), o=off, v=len(V), i=int(I.size), lo=[round(float(x), 2) for x in lo], e=[round(float(x), 2) for x in e], x=ecart(k, o, c))
    if 'jambe' in o: p, a, s = o['jambe']; d['jambe'] = [[round(float(x), 3) for x in p], [round(float(x), 5) for x in a], round(float(s), 5)]
    if 'axe' in o: p, a, s = o['axe']; d['axe'] = [[round(float(x), 3) for x in p], [round(float(x), 5) for x in a], s]
    P.append(d); B += [q, n, i]; off += len(q)+len(n)+len(i); nt += len(t)
ch = {}
for g in ('AVD', 'AVG', 'ARD', 'ARG', 'P'): v = tri(O['cloche_'+g]['m'])[0]; ch[g] = [round(float(x), 2) for x in (v.min(0)+v.max(0))/2]
hx = lambda y: float(F.x_bf(y)-F.C_ELEV*F.corde(y)); el = [[hx(y), y, float(F.z_surface(hx(y), y)[1])] for y in (352., 600.)]
__import__('os').makedirs('../page', exist_ok=True)
open('../page/modele.js', 'w').write('window.MODELE='+json.dumps(dict(pieces=P, moyeux=ch, elevon=el, cg=[F.X_CG, 0, 3.3]), ensure_ascii=False, separators=(',', ':'))+';\nwindow.MODELE.b="'+base64.b64encode(b''.join(B)).decode()+'";\n')
open('../page/vol.js', 'w').write('// Le programme de vol (Rust, crate elanion-noyau) et le simulateur, compilés en WebAssembly.\nwindow.VOL="'+base64.b64encode(open(sys.argv[1], 'rb').read()).decode()+'";\n')
print(len(P), 'pièces', nt, 'triangles', off//1024, 'Ko')

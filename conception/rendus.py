"""Images fixes. Usage : python rendus.py avion.pkl sortie/ decor|studio nom1,nom2 [largeur] [échantillons]"""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from scene import *
pkl, out, lieu, noms = sys.argv[1:5]; w = int(sys.argv[5]) if len(sys.argv) > 5 else 1600; ech = int(sys.argv[6]) if len(sys.argv) > 6 else 64
S = Scene(pkl, w, w*10//16, ech); V = ('AVD', 'AVG', 'ARD', 'ARG')
if lieu == 'decor':
    S.ciel(); S.desert(); S.flou(V+('P',))
    def sol(): S.sc.render.use_motion_blur = False; S.pose(cap=0); S.volets(0); S.train(1); S.camera((-15.5, -11.5, 4.6), (.9, .35, 1.0), 44)
    def envol(): S.sc.render.use_motion_blur = True; S.pose(z=1.25, tangage=2, roulis=-3, cap=8); S.volets(1); S.train(1); S.camera((-12.5, -8.2, 6.6), (.3, .1, 13.6), 40)
    def dessous(): S.sc.render.use_motion_blur = True; S.pose(z=3.2, tangage=9, roulis=6); S.volets(1); S.train(.45); S.camera((-9.5, -4.6, 24), (.5, .3, 33.4), 40)
    def croisiere(): S.sc.render.use_motion_blur = True; S.pose(z=9, tangage=4, roulis=-16, cap=0); S.volets(0); S.train(0); S.camera((-12, -12.5, 95.5), (.6, .1, 91.7), 42)
    def volets(): S.sc.render.use_motion_blur = False; S.pose(); S.volets(.62); S.train(1); S.camera((-4.6, -4.7, 4.2), (-.55, -1.55, 1.5), 62, 5.7, 5)
    def ventre(): S.sc.render.use_motion_blur = True; S.pose(z=3.4, tangage=11, roulis=8); S.volets(0); S.train(0); S.camera((-10.0, -5.2, 24), (.55, .25, 35.6), 40)
    def dos(): S.sc.render.use_motion_blur = True; S.pose(z=9, tangage=2, roulis=158, cap=0); S.volets(0); S.train(0); S.camera((-12.5, -11.5, 93.6), (.6, .1, 91.8), 44)
    def arriere(): S.sc.render.use_motion_blur = True; S.pose(z=.55, tangage=1); S.volets(.0); S.train(1); S.camera((11.5, -7.6, 9.6), (.9, -.1, 7.0), 46)
else:
    S.studio()
    def eclate():
        """Moitié droite montée, moitié gauche éclatée."""
        S.neuf(); S.pose(cap=0)
        for k, o in S.O.items():
            d = S.D[k]; v = d['v']; c = (v.min(0)+v.max(0))/2; q = Vector((0, 0, 0)); b = k.split('_')[0]; g = d['grp']; ga = c[1] < -20
            if ga and k[0] == 'G' and k[1:].isdigit(): n = int(k[1:]); q = Vector(((-.45 if n in (1, 3, 5) else .45) if n < 7 else 0, -{1: 1.1, 2: 1.1, 3: 2.3, 4: 2.3, 5: 3.4, 6: 3.4, 7: 4.4}[n], 0))
            elif ga and b in ('elevon', 'guignol'): q = Vector((1.5, -3.9, 0))
            elif ga and '_el_' in k: q = Vector((.45, -3.4, -.9))
            elif ga and b == 'derive': q = Vector((.6, -2.3, 1.8))
            elif ga and g[-3:] in ('AVG', 'ARG'):
                h = 2.9 if 'bague_haut' in k else 1.55 if 'bague_bas' in k else 4.2 if '_H' in k else .6 if k[3:4] == 'B' or 'barre_B' in k else 2.2 if 'helice' in k else 1.95 if 'cloche' in k or 'stator' in k else 1.6; q = Vector((-.45 if 'AV' in g else .45, -1.7, h+(.0 if 'AV' in g else .35)))
            elif b in ('jambe', 'semelle', 'berceau', 'biellette') or 'servo_train' in k:
                if ga or 'nez' in k: q = Vector((-.2 if 'nez' in k else .45, 0 if 'nez' in k else -2.75, {'berceau': -1.1, 'biellette': -1.5, 'jambe': -2.0, 'semelle': -2.25}.get(b, -.65)))
            elif k == 'optique': q = Vector((.2, 0, -1.0))
            elif k == 'trappe_avant': q = Vector((-.3, 0, 2.6))
            elif k == 'trappe_arriere': q = Vector((.3, 0, 2.6))
            elif g == 'elec' or k == 'platine': q = Vector((-.3 if k == 'batterie' else .1, 0, 1.5 if k != 'platine' else 1.35))
            elif k == 'bloc_moteur': q = Vector((1.0, 0, 0))
            elif g in ('P', 'h_P'): q = Vector((1.9, 0, 0)) if 'helice' not in k and 'cone' not in k else Vector((2.6, 0, 0))
            elif k == 'pitot': q = Vector((-.8, 0, 0))
            o.location = o.location+q
        S.camera((-13.5, -21, 15.5), (.95, -2.3, 1.1), 50)
    def interieur():
        S.neuf(); S.pose(); x, y = rayons_x('x', (.55, .72, 1), .5), rayons_x('x2', (1, .55, .25), .8, .4)
        for k, o in S.O.items():
            if S.D[k]['mat'] == 'coque' and not ('berceau' in k or 'biellette' in k or 'jambe' in k or 'bras' in k or 'barre' in k or k == 'platine'): o.data.materials[0] = y if k[2:3] == '_' and 'bague' in k else x
            if k[2:3] == '_' and k[3] in 'HB' and k[4:5].isdigit(): o.hide_render = True
        for m in ('carbone', 'moteur', 'helice', 'carte'): S.M[m].node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value = (.10, .11, .13, 1)
        S.camera((-10, -11.5, 14.5), (.45, -.3, .55), 50)
    def cassette():
        S.neuf(); S.pose()
        for k, o in S.O.items():
            if S.D[k]['grp'] not in ('AVD', 'h_AVD'): o.hide_render = True
        S.avion.matrix_world = Matrix.Translation(-Vector((F_AV, 1.25, 0)))
        for k, o in S.O.items(): o.location = o.location+Vector((0, 0, 1.25 if 'bague_haut' in k else 2.35 if k[3:4] == 'H' or 'barre_H' in k else .62 if 'helice' in k else .28 if 'cloche' in k or 'stator' in k else -.95 if k[3:4] == 'B' or 'barre_B' in k else 0))
        S.camera((-6.6, -7.8, 5.6), (0, .05, 1.0), 52)
    import re
    E_ = [r'^(stator|cloche)_AVD|^AV_bague_bas_D', r'^AV_(H|B|barre|bague_haut|bras).*_D$|^helice_AVD|^servo_AVD', r'^fuselage|^longeron|^platine', r'^[DG][12]$|^servo_A', r'^[DG][34]$', r'^(AV|AR)_|_(AVD|AVG|ARD|ARG)$', r'^[DG][567]$|_el_|^elevon|^guignol', r'^derive|^bloc|_P$', r'jambe|semelle|berceau|biellette|servo_train', r'pitot|batterie|controleur|pico|esc|bec|recepteur|trappe|optique|gps']
    def etape(n):
        def f():
            S.neuf(); S.pose(); neuf = S.M.get('neuf') or matiere('neuf', (.80, .20, .045), .45); S.M['neuf'] = neuf; banc = n <= 2
            for k, o in S.O.items():
                deja = any(re.search(e, k) for e in (E_[:n-1] if banc else E_[2:n-1])); ici = bool(re.search(E_[n-1], k)); o.hide_render = not (deja or ici)
                if ici and (S.D[k]['mat'] == 'coque' or k.startswith('longeron')): o.data.materials[0] = neuf
                if n == 10 and k.startswith('trappe'): o.location = Vector((0, 0, 1.5))
            if n == 6:
                for k, o in S.O.items():
                    if S.D[k]['grp'][-3:] in V and not k.startswith('servo') and 'bras' not in k: o.location = Vector((0, 0, -2.0))
            if banc: S.avion.matrix_world = Matrix.Translation(-Vector((F_AV, 1.25, 0))); S.camera((-2.3, -2.9, 2.7), (0, 0, .05), 46)
            elif n == 6: S.camera((-8.5, -11, -5.5), (.2, 0, .3), 46)
            elif n == 9: S.pose(z=0, roulis=180); S.train(.7); S.camera((-8.5, -11.5, 10.5), (.5, 0, 1.2), 41)       # à l'envers sur l'établi
            else: S.camera((-9.5, -11.5, 9.5), (.4, 0, .9), {3: 62, 4: 58, 5: 56}.get(n, 40))
        return f
    for q in range(1, 11): globals()['etape_%d' % q] = etape(q)
F_AV = 1.96
for n in noms.split(','): globals()[n](); S.rend(os.path.join(out, n+'.png'))

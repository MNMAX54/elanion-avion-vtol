"""Écrit 3-logiciel/noyau/src/geometrie.rs : cotes, masses et aérodynamique calculées, pour le contrôleur ET le simulateur."""
import json, forme as F
a, m = json.load(open('aero.json')), json.load(open('masses.json')); f = lambda x: repr(float('%.6g' % x))
S_FIN, BRAS = 2*.0182, (505-F.X_CG)/1000; import math
sv = S_FIN*math.cos(math.radians(25))**2; cnb = 2.5*sv*BRAS/(a['S']*a['b'])
C = dict(MASSE=m['masse'], I_ROULIS=m['I'][0], I_TANGAGE=m['I'][1], I_LACET=m['I'][2], SURFACE=a['S'], ENVERGURE=a['b'], CORDE=a['cma'], CL0=a['CL0'], CL_ALPHA=a['CLa'], CM0=a['Cm0'], CM_ALPHA=a['Cma']-.018*2.5*.1,
 CL_ELEV=a['elev']['CL'], CM_ELEV=a['elev']['Cm'], CL_AIL=a['ail']['Cl'], CN_AIL=a['ail']['Cn'], CL_P=a['p']['Cl'], CM_Q=a['q']['Cm'], CL_Q=a['q']['CL'], CN_P=a['p']['Cn'], CL_R=a['r']['Cl'], K_INDUIT=a['k_induit'], CN_BETA=cnb, CN_R=-2*2.5*sv*BRAS**2/(a['S']*a['b']**2)-.004, CL_BETA=-.07, CY_BETA=-.28)
PI = [((F.X_CG-118.7)/1000, 0.003, .1289), ((F.X_CG-494)/1000, .207, .1289), ((F.X_CG-494)/1000, -.207, .1289)]
o = '//! Généré par conception/vers_rust.py — ne pas modifier à la main.\n'+''.join(f'pub const {k}: f32 = {f(v)};\n' for k, v in C.items())
o += '/// Hélices de sustentation : (x avant, y droite) en m depuis le centre de gravité. Ordre : AV droite, AR gauche, AV gauche, AR droite.\npub const VENTS: [(f32, f32); 4] = ['+', '.join('(%s, %s)' % (f((F.X_CG-x)/1000), f(y/1000)) for x, y in ((F.X_AV, 125), (F.X_AR, -125), (F.X_AV, -125), (F.X_AR, 125)))+'];\n'
o += f'/// Hauteur de l\'axe de l\'hélice propulsive au-dessus du centre de gravité (m).\npub const H_PROP: f32 = {f((F.Z_PROP-m["cg"][2])/1000)};\n/// Pieds, train sorti (x avant, y droite, z bas) en m.\npub const PIEDS: [[f32; 3]; 3] = [{", ".join("[%s, %s, %s]" % tuple(f(q) for q in p) for p in PI)}];\n'
open('../3-logiciel/noyau/src/geometrie.rs', 'w').write(o); print(o)

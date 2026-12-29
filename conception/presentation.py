"""Plans 3D de la vidéo de présentation (16:9).
Usage : python presentation.py avion.pkl vol.txt retour.txt dossier plan1,plan2 [échelle %] [pas entre images]
Les plans de studio (rayonx, cassette, montage, impression) se lancent un par un : ils ne partagent pas leur décor."""
import sys, os, json, re, subprocess, time; ICI = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, ICI)
from scene import *
from mathutils import Quaternion
from bpy_extras.object_utils import world_to_camera_view
import forme as F
pkl, vol, ret, out, plans = sys.argv[1], np.loadtxt(sys.argv[2]), np.loadtxt(sys.argv[3]), sys.argv[4], sys.argv[5].split(','); ech = int(sys.argv[6]) if len(sys.argv) > 6 else 100; pas = int(sys.argv[7]) if len(sys.argv) > 7 else 1
STUDIO = {'rayonx', 'cassette', 'montage', 'impression'}; SOIR = {'aube', 'aile', 'volets', 'final'}
S = Scene(pkl, 1920, 1080, 8 if not plans[0] in STUDIO else 20); sc = S.sc; c = sc.cycles; c.adaptive_threshold = .12; c.max_bounces = 3; c.denoiser = 'OPENIMAGEDENOISE'; c.denoising_quality = 'FAST'; c.denoising_use_gpu = True
sc.render.use_persistent_data = True; sc.render.resolution_percentage = ech; sc.render.image_settings.file_format = 'JPEG'; sc.render.image_settings.quality = 97
V = ('AVD', 'ARG', 'AVG', 'ARD'); CG = Vector((2.77, 0, 0)); C3 = Matrix(((-1, 0, 0), (0, 1, 0), (0, 0, -1)))
ds = lambda x: (lambda x: x*x*(3-2*x))(min(1, max(0, x)))
if plans[0] in STUDIO: S.studio()
else:
    if plans[0] in SOIR: S.ciel(haut=9, az=-150, force=.17)
    else: S.ciel()
    S.desert(); base = [m for m in bpy.data.meshes if m.name.startswith('Icosphere')]; random.seed(9)
    for i in range(1500):
        x, y = random.uniform(-900, 900), random.gauss(0, 90); t = min(3, .11*math.exp(random.gauss(.2, .8))); o = bpy.data.objects.new('p', random.choice(base)); o.location = (x, y, S.sol(x, y)+t*.15); o.scale = (t, t*random.uniform(.6, 1.2), t); o.rotation_euler = (0, 0, random.uniform(0, 6.28))
        if math.hypot(x, y) > 9: sc.collection.objects.link(o)
etat = {}
def balaie(g, ang):
    if etat.get(g) == ang: return
    etat[g] = ang; p, a, K = S.rot[g]
    for k in K:
        o = S.O[k]; o.animation_data_clear(); o.cycles.motion_steps = 5; o.rotation_mode = 'AXIS_ANGLE'
        for f, x in ((0, -ang), (1, 0), (2, ang)): m = Matrix.Translation(p)@Matrix.Rotation(math.radians(x), 4, a)@Matrix.Translation(-p); o.location = m.translation; o.rotation_axis_angle = (math.radians(x), *a); o.keyframe_insert('rotation_axis_angle', frame=f); o.keyframe_insert('location', frame=f)
        for fc in fcurves(o):
            for kp in fc.keyframe_points: kp.interpolation = 'LINEAR'
HX = lambda y: float(F.x_bf(y)-F.C_ELEV*F.corde(y)); HZ = lambda y: float(F.z_surface(HX(y), y)[1])
def place(L, dec, vol_=None, z0=1.24):
    sc.render.use_motion_blur = True; sc.render.motion_blur_shutter = 1.
    q = Quaternion((L[4], L[5], L[6], L[7])).to_matrix(); R = (C3@q@C3).to_4x4(); p = Vector((-(L[1]-dec[0])*10, (L[2]-dec[1])*10, -L[3]*10-1.27+z0)); S.avion.matrix_world = Matrix.Translation(p)@R@Matrix.Translation(-CG); S.volets(L[8] if vol_ is None else vol_); S.train(L[17])
    for g, u in list(zip(V, L[9:13]))+[('P', L[13])]: balaie(g, round(min(120, u*400)/6)*6 if u > .03 else 0)
    for c_, d in (('D', L[14]), ('G', L[15])): s = 1 if c_ == 'D' else -1; h = [Vector((HX(y)*E, s*y*E, HZ(y)*E)) for y in (352, 600)]; S.O['elevon_'+c_].matrix_local = Matrix.Translation(h[0])@Matrix.Rotation(d*s, 4, (h[1]-h[0]).normalized())@Matrix.Translation(-h[0])
    sc.frame_set(1); return p
def pose_sol(k=0): sc.render.use_motion_blur = False; S.pose(); S.volets(k); S.train(1)
polaire = lambda p, r, a, z: p+Vector((r*math.cos(math.radians(a)), r*math.sin(math.radians(a)), z))
expo = lambda x: setattr(sc.view_settings, 'exposure', x)
i_dec = int(np.argmax(-vol[:, 3] > .16)); i_cr = int(np.argmax(vol[:, 16] == 4)); i_pied = int(np.argmax((vol[:, 17] < .98) & (vol[:, 0] > 6))); i_ton = int(np.argmax(np.abs(vol[:, 18]) > 2.2)); i_loop = int(np.argmax((np.abs(vol[:, 20]) > 25) & (vol[:, 0] > 45))); i_sol = int(np.argmax((-ret[:, 3] < .125) & (ret[:, 0] > 95)))
PTS = {}
def points(nom, i, D): PTS.setdefault(nom, {})[i] = {k: [round(q, 4) for q in world_to_camera_view(sc, S.cam, Vector(v))[:2]] for k, v in D.items()}
# ---------------------------------------------------------------- désert
def aube(i, u): expo(-.1); pose_sol(); S.camera((-16.5+2.2*u, -11.5+.9*u, 1.25), (1.1, .3, 2.35), 37)
def aile(i, u): expo(-.2); pose_sol(); S.camera((-5.2+3.4*u, -7.4+.9*u, 2.6+.2*u), (-.2+1.0*u, -1.9, 1.35), 48, 6.2, 3.5)
def volets(i, u): expo(-.3); pose_sol(ds((u-.42)/.36)); S.camera((-5.4+.9*u, -5.0+.3*u, 5.0-.7*u), (-.35, -.95, 1.35), 44, 6.8, 6)
def envol(i, u):
    """La caméra au sol suit l'avion, et le garde dans le tiers haut de l'image pour laisser la place au titre."""
    expo(-.25); L = vol[i_dec-14+i]; p = place(L, (0, 0)); foc = 30+34*ds(u*1.05); S.camera((-17, -12.5, 1.1), p+Vector((.4, .3, 0)), foc)
    haut = -.10+.56*ds((u-.04)/.34); S.cam.rotation_euler = (S.cam.rotation_euler.to_matrix()@Matrix.Rotation(-math.atan(haut*18*9/16/foc), 3, 'X')).to_euler()
def pieds(i, u): expo(-.25); L = vol[i_pied-10+i]; p = place(L, (L[1], L[2])); S.camera(polaire(p, 11.2, 212+34*u, -7.0), p+Vector((.4, .2, .1)), 34)
def bascule(i, u): expo(-.25); L = vol[i_cr-18+i]; p = place(L, (vol[i_cr, 1]-5, L[2])); S.camera(polaire(p, 13.4, 238-46*ds(u), 2.1-1.3*u), p+Vector((.4, .2, .5)), 34)
def bord(i, u):
    expo(-.25); j = i_cr+130; L = vol[j+i]; p = place(L, (vol[j+30, 1], L[2])); L0 = vol[j:j+60]; R = S.avion.matrix_world.to_3x3(); h = p+R@Vector((8.6, -3.9+1.0*u, 3.1)); S.camera(h, p+R@Vector((-9, 1.6, -1.6)), 24)
def suivi(j, i, m, r, a, z, foc): L = vol[j+i]; p = place(L, (vol[j+m, 1], vol[j+m, 2])); S.camera(p*.22+Vector((-(L[1]-vol[j+m, 1])*7.8, (L[2]-vol[j+m, 2])*7.8, p.z*.78))+Vector((r*math.cos(math.radians(a)), r*math.sin(math.radians(a)), z)), p, foc)
def tonneau(i, u): expo(-.25); suivi(i_ton-20, i, 40, 14, 228-28*u, -.6, 34)
def looping(i, u): expo(-.25); suivi(i_loop-16, round(i*1.6), 66, 18.5, 262-26*u, -1.5, 33)
def pose_(i, u): expo(-.25); L = ret[min(len(ret)-1, i_sol-78+i)]; p = place(L, (ret[i_sol, 1], ret[i_sol, 2]), z0=1.24); S.camera((-15.5+1.5*u, -12.0, 1.7), Vector((.6, .4, 2.2))*.55+p*.45, 32)
def final(i, u): expo(-.05); pose_sol(); S.camera(polaire(Vector((.5, 0, 0)), 19-1.5*u, 322+15*u, 1.7+.7*u), (.3, 0, 2.9), 36)
# ---------------------------------------------------------------- studio
COQ = lambda k: S.D[k]['mat'] == 'coque'; milieu = {k: (d['v'].min(0)+d['v'].max(0))/2 for k, d in S.D.items()}
def studio_neuf(nom):
    """Vrai la première fois qu'un plan de studio s'installe : pièces remises à zéro, sans animation."""
    if etat.get('lieu') == nom: return False
    [etat.pop(g, None) for g in V+('P',)]; etat['lieu'] = nom
    for o in S.O.values(): o.animation_data_clear(); o.rotation_mode = 'XYZ'
    S.neuf(); sc.render.use_motion_blur = False; return True
def rayonx(i, u):
    if studio_neuf('rx'):
        x, y = rayons_x('x', (.55, .72, 1), .5), rayons_x('x2', (1, .55, .25), .8, .4); S.neuf()
        for k, o in S.O.items():
            if COQ(k) and not re.search('berceau|biellette|jambe|bras|barre|platine', k): o.data.materials[0] = y if k[2:3] == '_' and 'bague' in k else x
            if k[2:3] == '_' and k[3] in 'HB' and k[4:5].isdigit(): o.hide_render = True
        for m in ('carbone', 'moteur', 'helice', 'carte'): S.M[m].node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value = (.10, .11, .13, 1)
        sc.render.use_motion_blur = True; sc.render.motion_blur_shutter = 1.; [balaie(g, 78) for g in V+('P',)]
    S.pose(); S.train(1-ds((u-.62)/.25)); sc.frame_set(1); S.camera(polaire(Vector((.5, 0, .6)), 16.4-1.4*u, 214+40*u, 13.2-3.4*u), (.55, 0, .35), 46); W = S.avion.matrix_world; q = lambda k: W@Vector(milieu[k]*E)
    points('rayonx', i, {**{'v'+g: q('cloche_'+g) for g in V}, 'P': q('helice_P'), 'bat': q('batterie'), 'pico': q('controleur'), 'pied': q('jambe_aile_D'), 'gps': q('gps')})
def cassette(i, u):
    expo(0)
    if studio_neuf('cas'):
        for k, o in S.O.items(): o.hide_render = S.D[k]['grp'] not in ('AVD', 'h_AVD')
        sc.render.use_motion_blur = False
    k = ds(u/.42)*(1-ds((u-.74)/.24)); S.volets(.12+.88*(ds((u-.08)/.3)*(1-ds((u-.66)/.22)))); S.avion.matrix_world = Matrix.Rotation(math.radians(-18+42*u), 4, 'Z')@Matrix.Translation(-Vector((1.96, 1.25, 0)))
    for n, o in S.O.items():
        if o.hide_render: continue
        q = Vector((0, 0, k*(1.25 if 'bague_haut' in n else 2.25 if n[3:4] == 'H' or 'barre_H' in n else .62 if 'helice' in n else .28 if 'cloche' in n or 'stator' in n else -.95 if n[3:4] == 'B' or 'barre_B' in n else 0)))
        if 'axe' in S.D[n]: o.location = o.location+q
        else: o.matrix_local = Matrix.Translation(q)
    S.camera((-6.5, -7.8, 5.2), (.95, -.79, .78), 48)
def ecart(k):
    """Position éclatée d'une pièce, des deux côtés de l'avion."""
    d = S.D[k]; c_ = milieu[k]; g = d['grp']; b = k.split('_')[0]; s = 1 if c_[1] > 0 else -1; q = Vector((0, 0, 0)); lat = abs(c_[1]) > 20
    if k[0] in 'DG' and k[1:].isdigit(): n = int(k[1:]); q = Vector(((-.5 if n in (1, 3, 5) else .5) if n < 7 else 0, {1: 1.2, 2: 1.2, 3: 2.5, 4: 2.5, 5: 3.7, 6: 3.7, 7: 4.9}[n], 0))
    elif b in ('elevon', 'guignol'): q = Vector((1.6, 4.2, 0))
    elif '_el_' in k: q = Vector((.5, 3.7, -1.0))
    elif b == 'derive': q = Vector((.7, 2.4, 2.1))
    elif lat and g[-3:] in V: q = Vector((-.5 if 'AV' in g else .5, 1.9, (3.1 if 'bague_haut' in k else 1.6 if 'bague_bas' in k else 4.6 if '_H' in k else .6 if k[3:4] == 'B' or 'barre_B' in k else 2.3 if 'helice' in k else 2.0 if 'cloche' in k or 'stator' in k else 1.7)+(0 if 'AV' in g else .4)))
    elif b in ('jambe', 'semelle', 'berceau', 'biellette') or 'servo_train' in k: q = Vector((-.3 if 'nez' in k else .5, 0 if 'nez' in k else 3.0, {'berceau': -1.2, 'biellette': -1.6, 'jambe': -2.1, 'semelle': -2.35}.get(b, -.7)))
    elif k == 'optique': q = Vector((.2, 0, -1.1))
    elif b == 'trappe': q = Vector((-.3 if 'avant' in k else .3, 0, 3.0))
    elif g == 'elec' or k == 'platine': q = Vector((-.3 if k == 'batterie' else .1, 0, 1.9 if k != 'platine' else 1.5))
    elif k == 'bloc_moteur': q = Vector((1.2, 0, 0))
    elif g in ('P', 'h_P'): q = Vector((2.9 if 'helice' in k or 'cone' in k else 2.1, 0, 0))
    elif k == 'pitot': q = Vector((-1.0, 0, 0))
    elif 'longeron' in k: q = Vector((0, 0, -1.6))
    return Vector((q.x, q.y*s if lat else q.y, q.z))
ORDRE = [r'^longeron|^platine', r'^[DG][12]$', r'^[DG][34]$', r'^(AV|AR)_|_(AVD|AVG|ARD|ARG)$', r'^[DG][567]$', r'_el_|^elevon|^guignol', r'^derive|^bloc|_P$', r'jambe|semelle|berceau|biellette|servo_train', r'.']
def montage(i, u):
    if studio_neuf('mon'):
        etat['q'] = {k: (ecart(k), next(n for n, e in enumerate(ORDRE) if re.search(e, k))) for k in S.O}
    S.pose()
    for k, o in S.O.items(): q, n = etat['q'][k]; t = (u-.05-.075*n)/.17; x = min(1, max(0, t)); o.location = q*(1-(1-(1-x)**3))
    S.camera(polaire(Vector((.6, 0, .6)), 32-11.5*ds(u), 222+34*u, 17-6.5*u), (.9, .2, .8+.3*(1-u)), 50)
def impression(i, u):
    if studio_neuf('imp'):
        for o in S.O.values(): o.hide_render = True
        noir = matiere('plateau', (.030, .032, .036), .55, .2); bpy.ops.mesh.primitive_cube_add(size=1, location=(0, 0, -.15)); o = bpy.context.object; o.scale = (25.6, 25.6, .3); o.data.materials.append(noir); etat['h'] = []
        lig = matiere('lignes', (.10, .11, .12), .6)
        for q in range(-4, 5):
            for a in (0, 1): bpy.ops.mesh.primitive_cube_add(size=1, location=(q*2.56*(a == 0), q*2.56*(a == 1), .005)); o = bpy.context.object; o.scale = (.03 if a == 0 else 25.6, .03 if a == 1 else 25.6, .012); o.data.materials.append(lig)
        m = bpy.data.materials.new('couches'); N, L = noeuds(m); b = N['Principled BSDF']; b.inputs['Base Color'].default_value = (.74, .73, .70, 1); b.inputs['Roughness'].default_value = .5; O_ = N['Material Output']; g = N.new('ShaderNodeNewGeometry'); se = N.new('ShaderNodeSeparateXYZ'); L.new(g.outputs['Position'], se.inputs[0]); h = N.new('ShaderNodeValue'); etat['h'] = h
        def op(o, a, k): n = N.new('ShaderNodeMath'); n.operation = o; L.new(a, n.inputs[0]); (L.new(k, n.inputs[1]) if not isinstance(k, float) else setattr(n.inputs[1], 'default_value', k)); return n.outputs[0]
        dz = op('SUBTRACT', h.outputs[0], se.outputs[2]); on = op('LESS_THAN', se.outputs[2], h.outputs[0]); on.node.inputs[1].default_value = 0; neuf = op('LESS_THAN', dz, .10)
        e1 = N.new('ShaderNodeEmission'); e1.inputs[0].default_value = (.95, .28, .08, 1); e1.inputs[1].default_value = 1.1; plat = N.new('ShaderNodeBsdfDiffuse'); plat.inputs[0].default_value = (.80, .30, .13, 1); vide = N.new('ShaderNodeBsdfTransparent')
        w = N.new('ShaderNodeBump'); w.inputs['Strength'].default_value = .25; w.inputs['Distance'].default_value = .02; s_ = op('SINE', op('MULTIPLY', se.outputs[2], 120.), 0.); L.new(s_, w.inputs['Height']); L.new(w.outputs[0], b.inputs['Normal'])
        def mel(f, a, z): n = N.new('ShaderNodeMixShader'); L.new(f, n.inputs[0]); L.new(a, n.inputs[1]); L.new(z, n.inputs[2]); return n.outputs[0]
        L.new(mel(on, vide.outputs[0], mel(neuf, mel(g.outputs['Backfacing'], b.outputs[0], plat.outputs[0]), e1.outputs[0])), O_.inputs[0])
        for f, x, y, r in (('1-LW-ASA/D4', 0, 0, 0),):
            bpy.ops.wm.stl_import(filepath=os.path.join(ICI, '..', '1-imprimer', f+'.stl')); o = bpy.context.object; v = np.array([q.co[:] for q in o.data.vertices])*.1; ce = (v.min(0)+v.max(0))/2; ce[2] = v[:, 2].min(); v = v-ce
            for q, w_ in zip(o.data.vertices, v): q.co = w_
            o.location = (x, y, .02); o.scale = (1, 1, 1); o.data.materials.clear(); o.data.materials.append(m); o.data.shade_smooth(); o.data.set_sharp_from_angle(angle=math.radians(24)); etat['haut'] = float(v[:, 2].max()); etat['v'] = v; etat['o'] = (x, y)
        laiton = matiere('laiton', (.70, .45, .16), .3, 1); bpy.ops.mesh.primitive_cone_add(vertices=24, radius1=.05, radius2=.42, depth=.6); t = bpy.context.object; t.data.materials.append(laiton); bpy.ops.mesh.primitive_cube_add(size=1); k = bpy.context.object; k.scale = (1.7, 1.3, 1.5); k.data.materials.append(S.M['moteur']); etat['buse'] = (t, k)
    expo(-.5); sc.render.use_motion_blur = False; h = .05+(etat['haut']*1.004)*ds(u*.96+.02); etat['h'].outputs[0].default_value = h
    v = etat['v']; pr = v[np.abs(v[:, 2]-h) < 1.2]; pr = pr if len(pr) else v; a = i*2.399; d = np.array([math.cos(a), math.sin(a)]); j = pr[np.argmax(pr[:, :2]@d)]; x, y = j[0]+etat['o'][0], j[1]+etat['o'][1]
    etat['buse'][0].location = (x, y, h+.32); etat['buse'][1].location = (x, y, h+1.35); S.camera(polaire(Vector((0, 0, 0)), 56-5*u, 236+24*u, 33-6*u), (5.5, -3.7, 1.6), 46)
# échantillons, traversées de surfaces transparentes et résolution (%) des plans lourds
REGLE = dict(rayonx=(10, 16, 67), montage=(12, 6, 80), impression=(10, 6, 80), cassette=(20, 24, 100))
PLANS = dict(aube=96, aile=96, volets=96, envol=96, pieds=72, bascule=108, bord=60, tonneau=84, looping=84, pose_=108, final=108, rayonx=120, cassette=96, montage=120, impression=96)
def secteur():
    """Sur batterie, on attend : le rendu viderait le Mac."""
    while 'AC Power' not in subprocess.run(['pmset', '-g', 'batt'], capture_output=True, text=True).stdout: print('PAUSE : Mac débranché', flush=True); time.sleep(20)
if __name__ == '__main__':
    os.makedirs(out, exist_ok=True)
    for nom in plans:
        n = PLANS[nom]; a, b, r = REGLE.get(nom, (8, 8, 80)); c.samples = a; c.transparent_max_bounces = b; sc.render.resolution_percentage = r*ech//100
        for i in range(0, n, pas):
            fic = os.path.join(out, '%s_%04d.jpg' % (nom, i)); fait = os.path.exists(fic)
            if fait and nom != 'rayonx': continue
            if i % 12 == 0: secteur()
            globals()[nom](i, i/(n-1))
            if not fait: S.rend(fic)
        if nom in PTS: json.dump(PTS[nom], open(os.path.join(out, nom+'.json'), 'w'))

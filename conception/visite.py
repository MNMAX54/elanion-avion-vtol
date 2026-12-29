"""Visite guidée des composants : un seul plan continu, une pièce après l'autre.
Usage : python visite.py avion.pkl visite.pkl dossier début fin [pas] [échelle %]   (python avec bpy)
        python visite.py avion.pkl visite.pkl dossier essais 3,7,9 [échelle %]       (une image au milieu de ces étapes)"""
import sys, os, json, re, subprocess, time; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from scene import *
from bpy_extras.object_utils import world_to_camera_view
# nom, durée (images), pièces qui sortent, levée (dixièmes de m), rotation (degrés), azimut, hauteur de la caméra (degrés), largeur cadrée (mm)
ETAPES = [
 ('pitot',     144, 'pitot',     (-.2, 0, .55), (0, 0, 0),    238, 34, 236),
 ('esc4',      144, 'esc4',      (0, 0, 1.25),  (0, 0, 0),    222, 46, 150),
 ('batteries', 144, 'batteries', (0, 0, 1.35),  (0, 0, 0),    228, 27, 300),
 ('moteur',    144, 'moteur',    (0, 0, 1.45),  (0, 0, 0),    232, 25, 98),
 ('helice',    120, 'moteur',    (0, 0, 1.45),  (0, 0, 0),    222, 33, 190),
 ('volets',    168, 'cassette',  (0, 0, 1.35),  (0, 0, 0),    236, 30, 292),
 ('servo',     144, 'servo',     (0, 0, 1.35),  (0, 0, 0),    250, 24, 92),
 ('optique',   144, 'optique',   (0, 0, -.95),  (0, 0, 0),    214, -60, 84),
 ('pico',      168, 'cerveau',   (0, 0, 1.15),  (0, 0, 0),    226, 44, 92),
 ('gyro',      132, 'cerveau',   (0, 0, 1.15),  (0, 0, 0),    240, 47, 42),
 ('baro',      132, 'cerveau',   (0, 0, 1.15),  (0, 0, 0),    262, 45, 34),
 ('bec',       120, 'bec',       (0, 0, 1.25),  (0, 0, 0),    244, 38, 118),
 ('recepteur', 132, 'recepteur', (0, 0, 1.25),  (0, 0, 0),    232, 42, 74),
 ('gps',       144, 'gps',       (0, 0, .85),   (0, 0, 0),    226, 36, 74),
 ('esc1',      120, 'esc1',      (0, 0, 1.25),  (0, 0, 0),    248, 42, 134),
 ('moteur_P',  132, 'moteur_P',  (.55, 0, .75), (0, 0, 0),    292, 20, 104),
 ('helice_P',  120, 'moteur_P',  (.55, 0, .75), (0, 0, 0),    318, 16, 330),
 ('elevons',   144, '',          (0, 0, 0),     (0, 0, 0),    292, 32, 420),
 ('pieds',     168, '',          (0, 0, 0),     (0, 0, 0),    238, -24, 330),
 ('longerons', 132, 'longerons', (0, 0, 1.0),   (0, 0, 0),    218, 28, 900)]
INTRO, ENSEMBLE, FIN, VOY = 192, 216, 168, 40
DEB = [INTRO]
for e in ETAPES: DEB.append(DEB[-1]+e[1])
TOTAL = DEB[-1]+ENSEMBLE+FIN
def ds(x): x = min(1, max(0, x)); return x*x*x*(x*(6*x-15)+10)
def mel(a, b, k): return a+(b-a)*k
MAT = dict(pcb=((.012, .13, .055), .33, 0, .5), pcb_noir=((.016, .017, .020), .34, 0, .5), pcb_bleu=((.012, .045, .26), .33, 0, .5), pcb_violet=((.11, .018, .19), .33, 0, .5), puce=((.022, .022, .024), .42), blanc=((.82, .82, .80), .45), blanc_doux=((.55, .56, .56), .55), or_=((.86, .56, .20), .24, 1), etain=((.66, .67, .69), .24, 1), metal=((.68, .69, .71), .22, 1), acier=((.44, .45, .47), .34, 1), alu=((.085, .088, .096), .27, .9), alu_noir=((.03, .031, .034), .36, .6), anneau=((.85, .24, .06), .3, .5), ecrou=((.75, .20, .04), .28, .9), aimant=((.52, .52, .54), .26, 1), cuivre=((.80, .27, .09), .24, 1), laiton=((.78, .54, .20), .26, 1), rouge=((.60, .018, .014), .42), noir=((.022, .022, .024), .46), jaune_fil=((.74, .46, .02), .42), blanc_fil=((.70, .70, .68), .42), bleu_fil=((.02, .10, .55), .42), vert_fil=((.02, .30, .07), .42), marron=((.13, .045, .018), .45), orange=((.80, .20, .035), .42), jaune=((.80, .50, .03), .38), beige=((.52, .40, .26), .42), gaine=((.020, .022, .028), .24, 0, .7), servo=((.018, .06, .23), .26, 0, .4), silicone=((.50, .52, .54), .3, 0, .3), condo=((.02, .024, .05), .26, 0, .5), noir_mat=((.045, .047, .052), .5), verre=((.012, .014, .035), .03, 0, 1.), verre_rouge=((.10, .004, .006), .04, 0, 1.), ceramique=((.68, .62, .50), .42), argent=((.80, .79, .76), .3, 1), ferrite=((.05, .05, .055), .55), led=((.75, .80, .70), .25, 0, .5))
class Visite:
    def __init__(s, pkl, vis, moteur='EEVEE', ech=100):
        s.S = S = Scene(pkl, 1920, 1080, 16); s.sc = sc = S.sc; V = pickle.load(open(vis, 'rb')); s.C = V['C']; sc.render.resolution_percentage = ech; sc.render.image_settings.file_format = 'JPEG'; sc.render.image_settings.quality = 96; s.E = E
        if moteur == 'EEVEE':
            sc.render.engine = 'BLENDER_EEVEE_NEXT'; q = sc.eevee; q.taa_render_samples = int(os.environ.get('ECH', 24)); q.use_raytracing = True; q.ray_tracing_options.resolution_scale = os.environ.get('RT', '4'); q.use_shadows = True; q.shadow_ray_count = 1; q.shadow_step_count = 4; q.use_overscan = True; q.overscan_size = 6; q.fast_gi_method = 'AMBIENT_OCCLUSION_ONLY'; q.fast_gi_distance = .3
        else: c = sc.cycles; c.samples = 24; c.adaptive_threshold = .08; c.max_bounces = 4; c.denoiser = 'OPENIMAGEDENOISE'; c.denoising_quality = 'FAST'; c.denoising_use_gpu = True
        sc.view_settings.exposure = 0; s.monde(); s.M = {}
        for k, a in MAT.items(): k = k.rstrip('_'); s.M[k] = matiere('d_'+k, a[0], a[1], a[2] if len(a) > 2 else 0, 0, a[3] if len(a) > 3 else 0)
        for k in ('noir_mat', 'ceramique'): pass
        # coque : une version pleine qui peut disparaître, une version radiographie
        for n in ('coque', 'joint'): s.alpha(S.M[n])
        s.alpha(S.M['noir'], True); s.xr, s.xf = s.rayon((.42, .62, 1.), .5)
        for m, c, r in (('helice', (.055, .058, .066), .3), ('carbone', (.035, .037, .042), .28), ('servo', (.018, .06, .23), .3)): b = S.M[m].node_tree.nodes['Principled BSDF']; b.inputs['Base Color'].default_value = (*c, 1); b.inputs['Roughness'].default_value = r
        s.tresse(S.M['carbone']); s.fant = []; s.coq = [k for k, d in S.D.items() if d['mat'] == 'coque']
        for k in s.coq: o = S.O[k]; x = bpy.data.objects.new('x_'+k, o.data.copy()); x.data.materials[0] = s.xr; x.data.materials[0] = s.xr; sc.collection.objects.link(x); x.parent = o; x.visible_shadow = False; s.fant.append((k, x))
        # composants détaillés : ils remplacent les boîtes de la CAO
        for k in S.O:
            if k in ('batterie', 'esc4', 'esc1', 'bec', 'controleur', 'pico', 'recepteur', 'pitot', 'optique', 'gps') or k.startswith(('stator_', 'cloche_')): S.O[k].hide_render = True; S.O[k]['mort'] = 1
        s.L = {}; s.H = {}
        for g in dict.fromkeys(e[2] for e in ETAPES if e[2]): o = bpy.data.objects.new('L_'+g, None); sc.collection.objects.link(o); s.L[g] = o
        lien = dict(support='cerveau', moteur_AVD='moteur')
        for n, d in s.C.items():
            base = bpy.data.objects.new('C_'+n, None); sc.collection.objects.link(base); g = lien.get(n, n); base.parent = s.L.get(g); base.location = Vector(d['o'])*E; base.rotation_euler = [math.radians(a) for a in d['R']]; cl = bpy.data.objects.new('R_'+n, None); sc.collection.objects.link(cl); cl.parent = base; s.H[n] = (base, cl)
            for p in d['pieces']:
                me = bpy.data.meshes.new(n); me.from_pydata((p['v']*E).tolist(), [], p['t'].tolist()); me.shade_smooth(); me.set_sharp_from_angle(angle=math.radians(32)); me.materials.append(s.M[p['mat']]); o = bpy.data.objects.new(n+'_'+p['mat'], me); sc.collection.objects.link(o); o.parent = cl if p['sous'] else base
        for k in ('longeron_1', 'longeron_2'): S.O[k].parent = s.L['longerons']
        s.cas = [k for k, d in S.D.items() if d['grp'] == 'AVD' and d['mat'] == 'coque']
        b = s.H['servo'][0]; b.parent = s.L['servo']; sv = S.D['servo_AVD']['v']; s.sv0 = Vector((221.6, 49, (sv[:, 2].min()+sv[:, 2].max())/2-5.5))*E; b.location = s.sv0
        # lumières accrochées à la caméra : même éclairage à toutes les échelles
        s.lum = []
        for p, e, t, c in (((-.95, .9, .35), 1., .9, (1, .95, .88)), ((1.1, .75, -.75), .95, .7, (.72, .84, 1)), ((.15, 1.35, -.15), .42, .9, (1, 1, 1)), ((-1.2, -.2, -.8), .45, .8, (.55, .72, 1)), ((-.35, .25, 1.5), .5, .8, (1, .98, .95))): l = bpy.data.objects.new('l', bpy.data.lights.new('l', 'AREA')); l.data.color = c; sc.collection.objects.link(l); s.lum.append((l, Vector(p), e, t))
        s.points = {}; s.poses = [s.pose_etape(i) for i in range(len(ETAPES))]
    def monde(s):
        w = bpy.data.worlds.new('m'); s.sc.world = w; w.use_nodes = True; N, L = w.node_tree.nodes, w.node_tree.links; bg = N['Background']; lp = N.new('ShaderNodeLightPath'); c = N.new('ShaderNodeTexCoord'); se = N.new('ShaderNodeSeparateXYZ'); L.new(c.outputs['Generated'], se.inputs[0]); r = N.new('ShaderNodeValToRGB'); e = r.color_ramp.elements; e[0].position = .30; e[0].color = (.012, .016, .024, 1); e[1].position = .97; e[1].color = (.20, .215, .24, 1); k = e.new(.58); k.color = (.025, .033, .046, 1); k = e.new(.74); k.color = (.075, .09, .115, 1); mr = N.new('ShaderNodeMapRange'); mr.inputs[1].default_value = -1; L.new(se.outputs[2], mr.inputs[0]); L.new(mr.outputs[0], r.inputs[0])
        mx = N.new('ShaderNodeMix'); mx.data_type = 'RGBA'; L.new(lp.outputs['Is Camera Ray'], mx.inputs[0]); L.new(r.outputs[0], mx.inputs[6]); mx.inputs[7].default_value = (.0085, .0135, .022, 1); L.new(mx.outputs[2], bg.inputs[0])
    def alpha(s, m, simple=False):
        """L'opacité de la matière suit la couleur de l'objet (canal alpha)."""
        N, L = m.node_tree.nodes, m.node_tree.links; i = N.new('ShaderNodeObjectInfo'); L.new(i.outputs['Alpha'], N['Principled BSDF'].inputs['Alpha']); m.surface_render_method = 'DITHERED'
    def rayon(s, coul, force):
        m = bpy.data.materials.new('radio'); N, L = noeuds(m); o = N['Material Output']; t = N.new('ShaderNodeBsdfTransparent'); e = N.new('ShaderNodeEmission'); e.inputs[0].default_value = (*coul, 1); w = N.new('ShaderNodeLayerWeight'); w.inputs[0].default_value = .30; p = N.new('ShaderNodeMath'); p.operation = 'POWER'; p.inputs[1].default_value = 1.7; L.new(w.outputs['Facing'], p.inputs[0]); a = N.new('ShaderNodeMath'); a.operation = 'MULTIPLY_ADD'; a.inputs[1].default_value = .30; a.inputs[2].default_value = .008; L.new(p.outputs[0], a.inputs[0]); i = N.new('ShaderNodeObjectInfo'); f = N.new('ShaderNodeMath'); f.operation = 'MULTIPLY'; L.new(a.outputs[0], f.inputs[0]); L.new(i.outputs['Alpha'], f.inputs[1]); L.new(f.outputs[0], e.inputs[1]); x = N.new('ShaderNodeAddShader'); L.new(t.outputs[0], x.inputs[0]); L.new(e.outputs[0], x.inputs[1]); L.new(x.outputs[0], o.inputs[0]); m.surface_render_method = 'BLENDED'; m.use_transparent_shadow = True; m.show_transparent_back = True; return m, f
    def tresse(s, m):
        """Tissage du carbone."""
        N, L = m.node_tree.nodes, m.node_tree.links; b = N['Principled BSDF']; c = N.new('ShaderNodeTexCoord'); se = N.new('ShaderNodeSeparateXYZ'); L.new(c.outputs['Object'], se.inputs[0]); at = N.new('ShaderNodeMath'); at.operation = 'ARCTAN2'; ad = N.new('ShaderNodeVectorMath'); w = N.new('ShaderNodeTexWave'); w.inputs['Scale'].default_value = 9; w.bands_direction = 'DIAGONAL'; L.new(c.outputs['Object'], w.inputs['Vector']); r = N.new('ShaderNodeMapRange'); r.inputs[3].default_value = .20; r.inputs[4].default_value = .42; L.new(w.outputs['Fac'], r.inputs[0]); L.new(r.outputs[0], b.inputs['Roughness']); x = N.new('ShaderNodeMix'); x.data_type = 'RGBA'; x.inputs[6].default_value = (.018, .019, .022, 1); x.inputs[7].default_value = (.075, .078, .086, 1); L.new(w.outputs['Fac'], x.inputs[0]); L.new(x.outputs[2], b.inputs['Base Color'])
    # ------------------------------------------------ cadrages
    def pose_etape(s, i):
        n, d, g, lev, rot, az, el, large = ETAPES[i]; D, C = s.S.D, s.C; mm = lambda k: (D[k]['v'].min(0)+D[k]['v'].max(0))/2
        c = dict(pitot=(-34, 0, 1), esc4=(24, 0, -6), batteries=(140, 0, 14), moteur=(196, 125, 8), helice=(196, 125, 11), volets=(196, 125, 8), optique=(222.8, 0, -30), pico=(277, 11, 27), gyro=(261.8, -12, 23), baro=(289, -11.6, 23), bec=(330, -22, -7), recepteur=(334, 20, -9), gps=(287, 0, 46), esc1=(366, 6, -7), moteur_P=(599, 0, 26), helice_P=(600, 0, 26), elevons=(540, 440, 6), pieds=(488, 262, -30), longerons=(360, 0, 2)).get(n)
        if n == 'servo': c = s.sv0/E+Vector((3, 0, -4))
        return dict(c=Vector(c)*E+Vector(lev), az=az, el=el, l=large*E)
    def cam_a(s, i, f):
        p = s.poses[i]; m = DEB[i]+VOY/2+ETAPES[i][1]/2; u = (f-m)/ETAPES[i][1]; return p['c'], p['az']+13*u, p['el']+1.5*u, math.log(p['l']*(1.03-.06*u))
    def camera(s, f):
        """Position de la caméra : fondu continu entre les cadrages, avec un peu de recul pendant les trajets."""
        n = len(ETAPES); large = lambda az, l, el=33, c=(2.9, 0, .1): (Vector(c), az, el, math.log(l)); fin = DEB[-1]
        ouv = large(206+.10*min(f, 260), 15.2-.008*min(f, 260), 30, (2.9, 0, .2)); ens = large(214+.085*max(0, f-fin), 16.6, 50, (2.95, 0, .1)); der = large(232+.13*(f-fin-ENSEMBLE), 16.2-.005*max(0, f-fin-ENSEMBLE), 22, (2.9, 0, .6))
        if f < DEB[0]: a, b, k = ouv, s.cam_a(0, f), ds((f-DEB[0]+52)/(52+VOY*.7))
        elif f < fin:
            i = max(j for j in range(n) if DEB[j] <= f); a = s.cam_a(i-1, f) if i else ouv; b = s.cam_a(i, f); k = ds((f-DEB[i]+4)/(VOY+4)) if i else ds((f-DEB[0]+52)/(52+VOY*.7))
        elif f < fin+ENSEMBLE: a, b, k = s.cam_a(n-1, f), ens, ds((f-fin)/56)
        else: a, b, k = ens, der, ds((f-fin-ENSEMBLE)/70)
        d = (b[0]-a[0]).length; rec = 4*k*(1-k)*min(.75, .32*d/math.exp(max(a[3], b[3]))) if DEB[0] <= f < fin else 0
        c = a[0].lerp(b[0], k); az, el, l = mel(a[1], b[1], k), mel(a[2], b[2], k), math.exp(mel(a[3], b[3], k)+rec)
        # texte à gauche : le sujet est décalé vers la droite pendant la visite
        dec = ds((f-DEB[0]+30)/60)*(1-.25*ds((f-fin)/56)-.75*ds((f-fin-ENSEMBLE)/70)); return c, az, el, l, dec
    def image(s, f):
        S = s.S; n = len(ETAPES); fin = DEB[-1]; i = max([j for j in range(n) if DEB[j] <= f], default=-1) if f < fin else n; nom = ETAPES[i][0] if 0 <= i < n else ''; q = lambda j: f-DEB[j]
        # sorties et retours des composants
        for g, o in s.L.items():
            J = [j for j, e in enumerate(ETAPES) if e[2] == g]; a, b = DEB[J[0]], DEB[J[-1]+1]; k = ds((f-a-2)/34)*(1-ds((f-b+3)/30)); o.location = Vector(ETAPES[J[0]][3])*k; o.hide_render = False
            if g == 'servo': h = s.H['servo'][0]; h.rotation_euler = (0, math.radians(-90*(1-k)), math.radians(-28*k)); s.H['servo'][1].rotation_euler = (0, 0, math.radians(62*math.sin((f-a-40)*.075)*ds((f-a-38)/12))); [setattr(x, 'hide_render', k < .004) for x in h.children+s.H['servo'][1].children]; S.O['servo_AVD'].hide_render = k >= .004
        # coque : pleine au début et à la fin
        pl = max(1-ds((f-78)/62), ds((f-fin-ENSEMBLE-6)/60)); kv = 0
        j = [e[0] for e in ETAPES].index('volets'); kv = ds((f-DEB[j]-4)/26)*(1-ds((f-DEB[j+1])/24)); je = j_ = [e[0] for e in ETAPES].index('elevons'); ke = ds((f-DEB[je]-8)/26)*(1-ds((f-DEB[je+1])/24)); jp = je+1; kp = ds((f-DEB[jp]-8)/26)*(1-ds((f-DEB[jp+1])/24))
        voile = mel(1, .42, s.camera(f)[4])
        s.sc.eevee.taa_render_samples = 56 if any(.004 < q < .996 for q in (pl, kv, ke, kp)) else int(os.environ.get('ECH', 24))
        for k, x in s.fant:
            o = S.O[k]; loc = kv if k in s.cas else ke if k.split('_')[0] in ('elevon', 'guignol') else kp if re.match('jambe|berceau|biellette', k) else 0; a = max(pl, loc); o.color = (1, 1, 1, a); o.data.materials[0] = S.M['joint' if k[0] in 'DG' and k[1:].isdigit() else 'coque']; o.hide_render = a < .004; x.color = (1, 1, 1, (1-a)*voile); x.hide_render = a > .996
        for k in ('semelle_nez', 'semelle_aile_D', 'semelle_aile_G'): S.O[k].color = (1, 1, 1, 1)
        # mouvements : cassette, lamelles, hélices, élevons, pieds
        jm = [e[0] for e in ETAPES].index('moteur'); ouvre = ds((f-DEB[jm]+18)/26); fv = f-DEB[j]; v = ouvre*(1-ds((fv-52)/26))+ds((fv-92)/26)*(1-ds((f-DEB[j+1])/30)) if f < DEB[j+1]+40 else 0; v = min(1, v); S.volets(v, ['AVD'])
        lc = Matrix.Translation(Vector(ETAPES[j][3])*ds((fv-2)/34)*(1-ds((f-DEB[j+1]+3)/30))); s.L['cassette'].location = (0, 0, 0)
        for k in s.cas: S.O[k].matrix_local = lc@(s.ouvert(k, v) if 'axe' in S.D[k] else Matrix.Identity(4))   # (Blender ne relit matrix_local qu'après mise à jour)
        lm = s.L['moteur'].location.copy(); h, cl = s.H['moteur_AVD']; fm = f-DEB[jm]; sou = ds((fm-34)/22)*(1-ds((f-DEB[jm+1]+6)/26)); ang = .055*max(0, fm-30) if f < DEB[jm+2]+30 else 0; tours = ds((f-DEB[jm+1]-20)/50)*.30*max(0, f-DEB[jm+1]-20); a = ang+tours; cl.location = (0, 0, .19*sou); cl.rotation_euler = (0, 0, a); p = Vector((1.96, 1.25, 0)); mv = lc.translation if f >= DEB[j] else lm; mv = mv if mv.length > lm.length else lm
        if f >= DEB[j]: s.L['moteur'].location = mv; lm = mv
        S.O['helice_AVD'].matrix_local = Matrix.Translation(lm+p+Vector((0, 0, 1.15*sou)))@Matrix.Rotation(a, 4, 'Z')@Matrix.Translation(-p)
        jq = [e[0] for e in ETAPES].index('moteur_P'); fq = f-DEB[jq]; lq = s.L['moteur_P'].location; so = ds((fq-34)/22)*(1-ds((f-DEB[jq+1]+6)/26)); ap = .05*max(0, fq-30)+ds((f-DEB[jq+1]-16)/50)*.22*max(0, f-DEB[jq+1]-16) if f < DEB[jq+2]+30 else 0; h, cl = s.H['moteur_P']; cl.location = (0, 0, .16*so); cl.rotation_euler = (0, 0, ap); p = S.rot['P'][0]
        for k in ('helice_P', 'cone_P'): S.O[k].matrix_local = Matrix.Translation(lq+p+Vector((1.15*so, 0, 0)))@Matrix.Rotation(ap, 4, 'X')@Matrix.Translation(-p)
        fe = f-DEB[je]; br = 24*math.sin((fe-34)*.085)*ds((fe-34)/20)*(1-ds((f-DEB[je+1]+14)/16)); hx = lambda y: S.D['elevon_D']['v']
        for c_, sg in (('D', 1), ('G', -1)):
            P = s.charn(c_); S.O['elevon_'+c_].matrix_local = P(br*sg); S.O['guignol_'+c_].matrix_local = P(br*sg)
        fp = f-DEB[jp]; S.train(1-ds((fp-62)/34)+ds((fp-120)/30) if 0 <= fp < 200 else 1)
        # caméra et lumière
        c, az, el, l, dec = s.camera(f); F_ = 58; d = l*F_/36; v = Vector((math.cos(math.radians(az))*math.cos(math.radians(el)), math.sin(math.radians(az))*math.cos(math.radians(el)), math.sin(math.radians(el)))); S.camera(c+v*d, c, F_, d, 4.5); cam = s.sc.camera; cam.data.shift_x = -.185*dec; cam.data.clip_start = .02; cam.data.dof.aperture_fstop = mel(16, max(1.8, min(8, 1.1*l)), dec); R = cam.rotation_euler.to_matrix()
        for o, p, e, t in s.lum: q = R@(p*l*1.15); o.location = c+q; o.rotation_euler = (-q).to_track_quat('-Z', 'Y').to_euler(); o.data.energy = e*26*l*l; o.data.size = t*l
        if f >= fin or f < DEB[0]: bpy.context.view_layer.update(); W = lambda k: Vector(s.C[k]['o'])*E; s.points[f] = {k: [round(x, 4) for x in world_to_camera_view(s.sc, cam, W(k))[:2]] for k in s.C if k != 'servo'}
    def ouvert(s, k, q): p, a, sg = s.S.D[k]['axe']; p = Vector(p*E); return Matrix.Translation(p)@Matrix.Rotation(sg*q*math.pi/2, 4, Vector(a))@Matrix.Translation(-p)
    def charn(s, c_):
        import forme as Fo; sg = 1 if c_ == 'D' else -1; HX = lambda y: float(Fo.x_bf(y)-Fo.C_ELEV*Fo.corde(y)); h = [Vector((HX(y)*E, sg*y*E, float(Fo.z_surface(HX(y), y)[1])*E)) for y in (352, 600)]; return lambda a: Matrix.Translation(h[0])@Matrix.Rotation(math.radians(a), 4, (h[1]-h[0]).normalized())@Matrix.Translation(-h[0])
def courant(): 
    t = subprocess.run(['pmset', '-g', 'batt'], capture_output=True, text=True).stdout; return 'AC Power' in t or int(re.search(r'(\d+)%', t)[1]) > 35
if __name__ == '__main__':
    pkl, vis, out = sys.argv[1:4]; os.makedirs(out, exist_ok=True)
    if sys.argv[4] == 'essais':
        V = Visite(pkl, vis, os.environ.get('MOTEUR', 'EEVEE'), int(sys.argv[6]) if len(sys.argv) > 6 else 50); im = [int(DEB[int(x)]+(ETAPES[int(x)][1]+VOY)*.5) if '=' not in x else int(x[1:]) for x in sys.argv[5].split(',')]
    else: a, b = int(sys.argv[4]), int(sys.argv[5]); pas = int(sys.argv[6]) if len(sys.argv) > 6 else 1; V = Visite(pkl, vis, 'EEVEE', int(sys.argv[7]) if len(sys.argv) > 7 else 100); im = range(a, min(b, TOTAL), pas)
    print('TOTAL', TOTAL, DEB, flush=True)
    if out.endswith('points'): [V.image(f) for f in range(DEB[-1], TOTAL)]; json.dump(V.points, open(out+'.json', 'w')); sys.exit()
    for f in im:
        fic = os.path.join(out, '%04d.jpg' % f)
        if os.path.exists(fic) and sys.argv[4] != 'essais': continue
        while f % 24 == 0 and not courant(): print('PAUSE : batterie faible, branche le Mac', flush=True); time.sleep(20)
        t = time.time(); V.image(f); V.S.rend(fic); print(f, round(time.time()-t, 2), 's', flush=True)

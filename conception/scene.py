"""Scène Blender (Cycles) : l'avion exact de la CAO, un désert rouge, un ciel de fin d'après-midi.
Usage : python scene.py avion.pkl dossier_sortie image1,image2...   (python avec le module bpy)"""
import bpy, sys, os, pickle, math, random, numpy as np
from mathutils import Matrix, Vector, Euler
E = 1/100      # 1 unité Blender = 10 cm
def noeuds(m): m.use_nodes = True; return m.node_tree.nodes, m.node_tree.links
def matiere(nom, coul, rug=.45, metal=0., grain=0., vernis=0.):
    m = bpy.data.materials.new(nom); N, L = noeuds(m); b = N['Principled BSDF']; b.inputs['Base Color'].default_value = (*coul, 1); b.inputs['Roughness'].default_value = rug; b.inputs['Metallic'].default_value = metal; b.inputs['Coat Weight'].default_value = vernis
    if grain:
        t = N.new('ShaderNodeTexNoise'); t.inputs['Scale'].default_value = 90; t.inputs['Detail'].default_value = 3; c = N.new('ShaderNodeTexCoord'); L.new(c.outputs['Object'], t.inputs['Vector']); h = N.new('ShaderNodeBump'); h.inputs['Strength'].default_value = grain; h.inputs['Distance'].default_value = .004; L.new(t.outputs['Fac'], h.inputs['Height']); L.new(h.outputs['Normal'], b.inputs['Normal'])
    return m
def rayons_x(nom, coul, force=.55, creux=.28):
    """Coque « radiographie » : invisible de face, lumineuse sur les bords."""
    m = bpy.data.materials.new(nom); N, L = noeuds(m); o = N['Material Output']; t = N.new('ShaderNodeBsdfTransparent'); e = N.new('ShaderNodeEmission'); e.inputs[0].default_value = (*coul, 1); e.inputs[1].default_value = force; w = N.new('ShaderNodeLayerWeight'); w.inputs[0].default_value = creux; r = N.new('ShaderNodeMapRange'); r.inputs[1].default_value = .12; r.inputs[2].default_value = 1; r.inputs[3].default_value = .025; r.inputs[4].default_value = .8; x = N.new('ShaderNodeMixShader'); L.new(w.outputs[1], r.inputs[0]); L.new(r.outputs[0], x.inputs[0]); L.new(t.outputs[0], x.inputs[1]); L.new(e.outputs[0], x.inputs[2]); L.new(x.outputs[0], o.inputs[0]); return m
def joints(m):
    """Assombrit les vrais plans de collage entre pièces imprimées (y = 40, 125, 206, 440 mm ; x = 276 mm)."""
    N, L = m.node_tree.nodes, m.node_tree.links; b = N['Principled BSDF']; c = N.new('ShaderNodeTexCoord'); se = N.new('ShaderNodeSeparateXYZ'); L.new(c.outputs['Object'], se.inputs[0])
    def op(o, a, k=None): n = N.new('ShaderNodeMath'); n.operation = o; L.new(a, n.inputs[0]); (L.new(k, n.inputs[1]) if hasattr(k, 'links') else setattr(n.inputs[1], 'default_value', k)) if k is not None else None; return n.outputs[0]
    ay = op('ABSOLUTE', se.outputs[1]); d = [op('ABSOLUTE', op('SUBTRACT', ay, v)) for v in (1.25, 2.06, 4.40)]; dx = op('ADD', op('ABSOLUTE', op('SUBTRACT', se.outputs[0], 2.76)), op('MULTIPLY', op('LESS_THAN', ay, .40), 1)); dx = op('ADD', dx, op('MULTIPLY', op('GREATER_THAN', ay, 4.4), 1))
    m1 = op('MINIMUM', op('MINIMUM', d[0], d[1]), op('MINIMUM', d[2], dx)); t = op('LESS_THAN', m1, .0045); mx = N.new('ShaderNodeMix'); mx.data_type = 'RGBA'; k = b.inputs['Base Color'].default_value; mx.inputs[6].default_value = k; mx.inputs[7].default_value = (k[0]*.38, k[1]*.38, k[2]*.38, 1); L.new(t, mx.inputs[0]); L.new(mx.outputs[2], b.inputs['Base Color']); return m
class Scene:
    def __init__(s, pkl, w=1600, h=1000, ech=64):
        bpy.ops.wm.read_factory_settings(use_empty=True); s.sc = sc = bpy.context.scene; s.D = pickle.load(open(pkl, 'rb')); random.seed(4)
        sc.render.engine = 'CYCLES'; pr = bpy.context.preferences.addons['cycles'].preferences; pr.compute_device_type = 'METAL'; pr.get_devices(); [setattr(d, 'use', True) for d in pr.devices]
        c = sc.cycles; c.device = 'GPU'; c.samples = ech; c.use_denoising = True; c.use_adaptive_sampling = True; c.adaptive_threshold = .03; c.max_bounces = 5; c.transparent_max_bounces = 24; c.sample_clamp_indirect = 6
        sc.render.resolution_x, sc.render.resolution_y = w, h; sc.view_settings.view_transform = 'AgX'; sc.view_settings.look = 'AgX - Medium High Contrast'; sc.view_settings.exposure = -.25; sc.render.image_settings.file_format = 'PNG'; sc.render.use_persistent_data = True
        s.M = dict(coque=matiere('coque', (.72, .715, .69), .46, 0, .10), noir=matiere('noir', (.02, .02, .022), .6), metal=matiere('metal', (.55, .55, .57), .3, 1), moteur=matiere('moteur', (.03, .03, .035), .28, .8), helice=matiere('helice', (.015, .015, .018), .3), servo=matiere('servo', (.03, .10, .38), .35), carbone=matiere('carbone', (.015, .015, .017), .32, 0, 0, .6), batterie=matiere('batterie', (.55, .28, .02), .4), carte=matiere('carte', (.02, .02, .025), .4), pcb=matiere('pcb', (.01, .16, .07), .4), puce=matiere('puce', (.02, .22, .10), .4))
        s.M['joint'] = joints(matiere('joint', (.72, .715, .69), .46, 0, .10))
        s.avion = bpy.data.objects.new('avion', None); sc.collection.objects.link(s.avion); s.O = {}; s.rot = {}
        for k, d in s.D.items():
            me = bpy.data.meshes.new(k); me.from_pydata((d['v']*E).tolist(), [], d['t'].tolist()); me.validate(); me.shade_smooth(); me.set_sharp_from_angle(angle=math.radians(24)); me.materials.append(s.M['joint' if k[0] in 'DG' and k[1:].isdigit() else d['mat']]); o = bpy.data.objects.new(k, me); sc.collection.objects.link(o); o.parent = s.avion; s.O[k] = o
        for g in ('AVD', 'AVG', 'ARD', 'ARG', 'P'):
            v = s.D['cloche_'+g]['v']; c = (v.min(0)+v.max(0))/2*E; s.rot[g] = (Vector(c), Vector((1, 0, 0)) if g == 'P' else Vector((0, 0, 1)), [k for k, d in s.D.items() if d['grp'] == 'h_'+g])
        s.cam = bpy.data.objects.new('cam', bpy.data.cameras.new('cam')); sc.collection.objects.link(s.cam); sc.camera = s.cam; s.cam.data.sensor_width = 36
    # --- animation de l'avion
    def volets(s, q, qui=None):
        for k, d in s.D.items():
            if 'axe' in d and (qui is None or d['grp'] in qui): p, a, sg = d['axe']; p = Vector(p*E); s.O[k].matrix_local = Matrix.Translation(p)@Matrix.Rotation(sg*q*math.pi/2, 4, Vector(a))@Matrix.Translation(-p)
    def train(s, k):
        """Pieds : 0 rentrés, 1 sortis."""
        for n, d in s.D.items():
            if 'jambe' in d: p, a, t = d['jambe']; p = Vector(p*E); s.O[n].matrix_local = Matrix.Translation(p)@Matrix.Rotation(k*t, 4, Vector(a))@Matrix.Translation(-p)
    def tourne(s, g, ang):
        p, a, K = s.rot[g]
        for k in K: s.O[k].matrix_local = Matrix.Translation(p)@Matrix.Rotation(ang, 4, a)@Matrix.Translation(-p)
    def flou(s, G, on=True):
        """Vrai flou de mouvement : chaque hélice balaie 120° (son pas de symétrie) pendant la pose."""
        s.sc.render.use_motion_blur = on; s.sc.render.motion_blur_shutter = 1.0
        for g in G:
            p, a, K = s.rot[g]
            for k in K:
                o = s.O[k]; o.cycles.motion_steps = 5; o.rotation_mode = 'AXIS_ANGLE'
                for f, x in ((0, -120), (1, 0), (2, 120)): m = Matrix.Translation(p)@Matrix.Rotation(math.radians(x), 4, a)@Matrix.Translation(-p); o.location = m.translation; o.rotation_axis_angle = (math.radians(x), *a); o.keyframe_insert('rotation_axis_angle', frame=f); o.keyframe_insert('location', frame=f)
                for fc in fcurves(o):
                    for kp in fc.keyframe_points: kp.interpolation = 'LINEAR'
        s.sc.frame_set(1)
    def pose(s, x=0, y=0, z=0, roulis=0, tangage=0, cap=0):
        """z = hauteur des pieds au-dessus du sol (m). Le modèle regarde vers -x."""
        c = Vector((2.77, 0, 0)); s.avion.matrix_world = Matrix.Translation((x*10, y*10, z*10+1.24))@Matrix.Rotation(math.radians(-cap), 4, 'Z')@Matrix.Rotation(math.radians(tangage), 4, 'Y')@Matrix.Rotation(math.radians(-roulis), 4, 'X')@Matrix.Translation(-c)
    def camera(s, p, t, f=50, nette=None, ouv=8.):
        s.cam.location = p; s.cam.rotation_euler = (Vector(t)-Vector(p)).to_track_quat('-Z', 'Y').to_euler(); s.cam.data.lens = f; s.cam.data.dof.use_dof = nette is not None
        if nette is not None: s.cam.data.dof.focus_distance = nette; s.cam.data.dof.aperture_fstop = ouv
        s.cam.data.clip_end = 60000
    def rend(s, f): s.sc.render.filepath = f; bpy.ops.render.render(write_still=True); print('image', f, flush=True)
    # --- décor
    def ciel(s, haut=24, az=-125, force=.13, nuages=True):
        w = bpy.data.worlds.new('ciel'); s.sc.world = w; w.use_nodes = True; N, L = w.node_tree.nodes, w.node_tree.links; bg = N['Background']; t = N.new('ShaderNodeTexSky'); t.sky_type = 'NISHITA'; t.sun_elevation = math.radians(haut); t.sun_rotation = math.radians(az); t.sun_intensity = .55; t.sun_size = math.radians(1.2); t.dust_density = 1.6; t.air_density = 1.1; bg.inputs[1].default_value = force
        if not nuages: L.new(t.outputs[0], bg.inputs[0]); return
        c = N.new('ShaderNodeTexCoord'); se = N.new('ShaderNodeSeparateXYZ'); L.new(c.outputs['Generated'], se.inputs[0])       # nuages : projection sur un plan d'altitude
        mz = N.new('ShaderNodeMath'); mz.operation = 'MAXIMUM'; mz.inputs[1].default_value = .04; L.new(se.outputs[2], mz.inputs[0]); co = N.new('ShaderNodeCombineXYZ')
        for i in (0, 1): d = N.new('ShaderNodeMath'); d.operation = 'DIVIDE'; L.new(se.outputs[i], d.inputs[0]); L.new(mz.outputs[0], d.inputs[1]); L.new(d.outputs[0], co.inputs[i])
        mp = N.new('ShaderNodeMapping'); mp.inputs['Scale'].default_value = (.55, 1.9, 1); mp.inputs['Rotation'].default_value = (0, 0, .6); L.new(co.outputs[0], mp.inputs[0]); n = N.new('ShaderNodeTexNoise'); n.inputs['Scale'].default_value = 1.1; n.inputs['Detail'].default_value = 9; n.inputs['Roughness'].default_value = .62; n.inputs['Distortion'].default_value = .9; L.new(mp.outputs[0], n.inputs['Vector'])
        r = N.new('ShaderNodeValToRGB'); r.color_ramp.elements[0].position = .47; r.color_ramp.elements[1].position = .78; L.new(n.outputs['Fac'], r.inputs[0]); h = N.new('ShaderNodeMapRange'); h.inputs[1].default_value = .03; h.inputs[2].default_value = .22; L.new(se.outputs[2], h.inputs[0]); mu = N.new('ShaderNodeMath'); mu.operation = 'MULTIPLY'; L.new(r.outputs[0], mu.inputs[0]); L.new(h.outputs[0], mu.inputs[1]); m2 = N.new('ShaderNodeMath'); m2.operation = 'MULTIPLY'; m2.inputs[1].default_value = .55; L.new(mu.outputs[0], m2.inputs[0])
        mx = N.new('ShaderNodeMix'); mx.data_type = 'RGBA'; L.new(m2.outputs[0], mx.inputs[0]); L.new(t.outputs[0], mx.inputs[6]); mx.inputs[7].default_value = (6.2, 5.9, 5.6, 1); L.new(mx.outputs[2], bg.inputs[0])
    def desert(s):
        from mathutils import noise
        def terrain(n, L, z0, nom, amp):
            u = np.linspace(-1, 1, n); u = np.sign(u)*np.abs(u)**2.2*L; X, Y = np.meshgrid(u, u, indexing='ij'); Z = np.array([[s.sol(x, y, amp) for y in u] for x in u])+z0; I = np.arange(n*n).reshape(n, n); q = np.stack([I[:-1, :-1], I[1:, :-1], I[1:, 1:], I[:-1, 1:]], -1).reshape(-1, 4); me = bpy.data.meshes.new(nom); me.from_pydata(np.stack([X, Y, Z], -1).reshape(-1, 3).tolist(), [], q.tolist()); me.shade_smooth(); o = bpy.data.objects.new(nom, me); s.sc.collection.objects.link(o); return o
        o = terrain(230, 26000, 0, 'sol', 1); m = bpy.data.materials.new('sable'); N, L = noeuds(m); b = N['Principled BSDF']; b.inputs['Roughness'].default_value = .95; c = N.new('ShaderNodeTexCoord')
        def bruit(sc, det=6): n = N.new('ShaderNodeTexNoise'); n.inputs['Scale'].default_value = sc; n.inputs['Detail'].default_value = det; L.new(c.outputs['Object'], n.inputs['Vector']); return n
        g, f, p = bruit(.05), bruit(1.7, 8), bruit(9, 4); r = N.new('ShaderNodeValToRGB'); e = r.color_ramp.elements; e[0].position = .32; e[0].color = (.27, .062, .022, 1); e[1].position = .72; e[1].color = (.50, .17, .065, 1); k = N.new('ShaderNodeMix'); k.inputs[0].default_value = .5; L.new(g.outputs['Fac'], k.inputs[2]); L.new(f.outputs['Fac'], k.inputs[3]); L.new(k.outputs[0], r.inputs[0]); L.new(r.outputs[0], b.inputs['Base Color'])
        b1 = N.new('ShaderNodeBump'); b1.inputs['Strength'].default_value = .55; b1.inputs['Distance'].default_value = .5; L.new(f.outputs['Fac'], b1.inputs['Height']); b2 = N.new('ShaderNodeBump'); b2.inputs['Strength'].default_value = .5; b2.inputs['Distance'].default_value = .08; L.new(p.outputs['Fac'], b2.inputs['Height']); L.new(b1.outputs['Normal'], b2.inputs['Normal']); L.new(b2.outputs['Normal'], b.inputs['Normal']); o.data.materials.append(m)
        pi = matiere('pierre', (.24, .075, .035), .9); base = []
        for i in range(6):
            bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=3, radius=1); q = bpy.context.object; q.data.materials.append(pi); q.location = (0, 0, -9000)
            for v in q.data.vertices: v.co *= 1+.55*noise.noise(v.co*1.3+Vector((i*7, 0, 0))); v.co.z *= .62
            base.append(q.data)
        for i in range(1500):
            a, d = random.uniform(0, 6.28), 4+abs(random.gauss(0, 1))*110; x, y = d*math.cos(a), d*math.sin(a); t = min(3.2, .10*math.exp(random.gauss(.2, .75))); o = bpy.data.objects.new('p', random.choice(base)); o.location = (x, y, s.sol(x, y)+t*.15); o.scale = (t, t*random.uniform(.6, 1.2), t); o.rotation_euler = (random.uniform(-.3, .3), random.uniform(-.3, .3), random.uniform(0, 6.28)); s.sc.collection.objects.link(o)
    @staticmethod
    def sol(x, y, amp=1):
        from mathutils import noise
        d = math.hypot(x, y); pl = min(1, max(0, (d-9)/60)); return amp*(noise.noise((x*.02, y*.02, 3))*1.1*pl+noise.noise((x*.0016, y*.0016, 7))*14*min(1, d/900)+max(0, noise.noise((x*.00022, y*.00022, 1))+.12)*900*min(1, max(0, (d-5000)/9000)))
    def studio(s):
        s.sc.view_settings.exposure = 0; w = bpy.data.worlds.new('s'); s.sc.world = w; w.use_nodes = True; w.node_tree.nodes['Background'].inputs[0].default_value = (.010, .016, .026, 1); w.node_tree.nodes['Background'].inputs[1].default_value = 1
        for p, e, t, c in (((-11, -12, 15), 4200, 7, (1, .96, .9)), ((14, 9, 9), 3000, 8, (.62, .78, 1)), ((-6, 14, 5), 1200, 6, (.7, .85, 1)), ((3, -3, 20), 1500, 10, (1, 1, 1))): l = bpy.data.objects.new('l', bpy.data.lights.new('l', 'AREA')); l.data.energy = e; l.data.size = t; l.data.color = c; l.location = p; l.rotation_euler = (Vector((0, 0, 1))-Vector(p)).to_track_quat('-Z', 'Y').to_euler(); s.sc.collection.objects.link(l)
    def neuf(s):
        """Remet chaque pièce à sa place, visible, avec sa matière."""
        for k, o in s.O.items(): o.matrix_local = Matrix.Identity(4); o.hide_render = False; o.data.materials[0] = s.M['joint' if k[0] in 'DG' and k[1:].isdigit() else s.D[k]['mat']]
def fcurves(o):
    a = o.animation_data.action
    try: return list(a.fcurves)
    except AttributeError: return [f for l in a.layers for st in l.strips for cb in st.channelbags for f in cb.fcurves]

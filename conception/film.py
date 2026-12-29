"""Film vertical : la caméra suit la trajectoire calculée par le vrai programme de vol.
Usage : python film.py avion.pkl traj.txt dossier largeur échantillons [plan:pas,...]"""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from scene import *
pkl, tr, out, w, ech = sys.argv[1], np.loadtxt(sys.argv[2]), sys.argv[3], int(sys.argv[4]), int(sys.argv[5]); choix = sys.argv[6].split(',') if len(sys.argv) > 6 else ['A:1', 'B:1', 'C:1', 'D:1', 'F:1', 'E:1']
S = Scene(pkl, w, w*16//9, ech); S.sc.cycles.adaptive_threshold = .08; S.sc.cycles.max_bounces = 3; S.sc.cycles.denoiser = 'OPENIMAGEDENOISE'; S.sc.cycles.denoising_quality = 'FAST'; S.ciel(); S.desert(); V = ('AVD', 'ARG', 'AVG', 'ARD')
base = [m for m in bpy.data.meshes if m.name.startswith('Icosphere')]; random.seed(9)
for i in range(2000):
    x, y = random.uniform(-900, 900), random.gauss(0, 60); t = min(3, .11*math.exp(random.gauss(.2, .8))); o = bpy.data.objects.new('p', random.choice(base)); o.location = (x, y, S.sol(x, y)+t*.15); o.scale = (t, t*random.uniform(.6, 1.2), t); o.rotation_euler = (0, 0, random.uniform(0, 6.28))
    if math.hypot(x, y) > 9: S.sc.collection.objects.link(o)
C3 = Matrix(((-1, 0, 0), (0, 1, 0), (0, 0, -1)))
def balaie(g, ang):
    p, a, K = S.rot[g]
    for k in K:
        o = S.O[k]; o.animation_data_clear(); o.cycles.motion_steps = 5; o.rotation_mode = 'AXIS_ANGLE'
        for f, x in ((0, -ang), (1, 0), (2, ang)): m = Matrix.Translation(p)@Matrix.Rotation(math.radians(x), 4, a)@Matrix.Translation(-p); o.location = m.translation; o.rotation_axis_angle = (math.radians(x), *a); o.keyframe_insert('rotation_axis_angle', frame=f); o.keyframe_insert('location', frame=f)
        for fc in fcurves(o):
            for kp in fc.keyframe_points: kp.interpolation = 'LINEAR'
S.sc.render.use_motion_blur = True; S.sc.render.motion_blur_shutter = 1.0; etat = {}
def place(L, dec, vol=None, tourne=None):
    """Applique une ligne de trajectoire ; dec recentre le décor (en m, nord/est)."""
    q = Quaternion((L[4], L[5], L[6], L[7])).to_matrix(); R = (C3@q@C3).to_4x4(); p = Vector((-(L[1]-dec[0])*10, (L[2]-dec[1])*10, -L[3]*10-1.27+1.24)); c = Vector((2.77, 0, 0)); S.avion.matrix_world = Matrix.Translation(p)@R@Matrix.Translation(-c); S.volets(L[8] if vol is None else vol); S.train(L[17])
    for g, u in list(zip(V, L[9:13]))+[('P', L[13])]:
        u = u if tourne is None else (tourne if g != 'P' else 0); a = round(min(120, u*400)/6)*6
        if etat.get(g) != a: balaie(g, a); etat[g] = a
    for c_, d in (('D', L[14]), ('G', L[15])):                       # élevons autour de leur charnière
        s = 1 if c_ == 'D' else -1; h = [Vector((HX(y)*E, s*y*E, HZ(y)*E)) for y in (352, 600)]; S.O['elevon_'+c_].matrix_local = Matrix.Translation(h[0])@Matrix.Rotation(d*s, 4, (h[1]-h[0]).normalized())@Matrix.Translation(-h[0])
    S.sc.frame_set(1); return p
from mathutils import Quaternion
import forme as F
HX = lambda y: float(F.x_bf(y)-F.C_ELEV*F.corde(y)); HZ = lambda y: float(F.z_surface(HX(y), y)[1])
ds = lambda x: x*x*(3-2*x)
i_dec = int(np.argmax(-tr[:, 3] > .16)); i_cr = int(np.argmax(tr[:, 16] == 4)); i_pied = int(np.argmax((tr[:, 17] < .98) & (tr[:, 0] > 6))); i_ton = int(np.argmax(np.abs(tr[:, 18]) > 2.2))
def film(nom, n, f, pas):
    for i in range(0, n, pas):
        fic = os.path.join(out, '%s_%04d.png' % (nom, i))
        if not os.path.exists(fic): f(i, i/(n-1)); S.rend(fic)
def A(i, u):   # les volets s'ouvrent
    S.sc.view_settings.exposure = -.7
    k = ds(min(1, max(0, (u-.12)/.42))); L = tr[0].copy(); place(L, (0, 0), k, ds(max(0, (u-.6)/.4))*.5); S.camera((-4.9+1.0*u, -4.9+.5*u, 5.4-.7*u), (-.55, -1.35, 1.35), 40, 5.9, 6)
def B(i, u):   # décollage, caméra au ras du sol
    S.sc.view_settings.exposure = -.3
    L = tr[i_dec-8+i]; p = place(L, (0, 0)); S.camera((-15.5, -15, 1.5), Vector((.3, .2, 1.2))*(1-ds(min(1, u*1.6)))+(p+Vector((.2, 0, -.6)))*ds(min(1, u*1.6)), 27)
def C(i, u):   # stationnaire vu de dessous
    L = tr[i_pied-8+i]; p = place(L, (L[1], L[2])); a = math.radians(205+38*u); S.camera(p+Vector((11.5*math.cos(a), 11.5*math.sin(a), -8.2)), p+Vector((.3, 0, .1)), 28)
def D(i, u):   # l'aile prend le relais, les volets se ferment
    L = tr[i_cr-14+i]; p = place(L, (tr[i_cr, 1]-5, L[2])); a = math.radians(238-46*ds(u)); S.camera(p+Vector((13.5*math.cos(a), 13.5*math.sin(a), 6.2-1.6*u)), p+Vector((.3, .1, -.15)), 28)
def F_(i, u):  # tonneau, la caméra vole à côté
    j = i_ton-14; L = tr[j+i]; m = tr[j+36]; p = place(L, (m[1], m[2])); a = math.radians(222-24*u); S.camera(p*.25+Vector((-(L[1]-m[1])*7.5, (L[2]-m[2])*7.5, p.z*.75))+Vector((15*math.cos(a), 15*math.sin(a), 2.4)), p, 30)
def E_(i, u):  # passage
    j = i_ton+130; L = tr[j+i]; m = tr[j+24]; p = place(L, (m[1], m[2])); S.camera((-4, -15, -m[3]*10-15 if -m[3]*10-15 > 3 else 3), p+Vector((0, 0, .5)), 34)
from mathutils import Quaternion
P = dict(A=(A, 40), B=(B, 54), C=(C, 54), D=(D, 80), F=(F_, 72), E=(E_, 46))
os.makedirs(out, exist_ok=True)
for c in choix: n, pas = c.split(':'); film(n, P[n][1], P[n][0], int(pas))

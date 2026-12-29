"""Musique et bruitages originaux, entièrement calculés. 120 battements/min, 24 images/s, 1824 images."""
import numpy as np, os, sys
from scipy.signal import butter, sosfilt, sosfiltfilt, fftconvolve
from scipy.io import wavfile
S = os.environ['S']; R = 48000; N = int(1824/24*R)+R; t = lambda n: np.arange(int(n))/R; im = lambda f: int(f/24*R); rng = np.random.default_rng(5); B = R//2
def filtre(x, f, typ='low', o=2): return sosfilt(butter(o, np.clip(np.array(f)/(R/2), 1e-4, .98), typ, output='sos'), x)
mus = np.zeros((N, 2)); sfx = np.zeros((N, 2)); batt = np.zeros((N, 2))
def pose(bus, x, i, g=1., pan=0.):
    i = int(i); x = x[:max(0, N-i)]
    if x.ndim == 1: x = np.stack([x*np.cos((pan+1)*np.pi/4), x*np.sin((pan+1)*np.pi/4)], 1)*1.414
    bus[i:i+len(x)] += x*g
hz = lambda m: 440*2**((m-69)/12)
def dents(f, n, det=(0,), ph=None):
    y = np.zeros(int(n))
    for d in det: p = (rng.random()+np.arange(int(n))*f*2**(d/1200)/R) % 1; y += 2*p-1
    return y/len(det)
def env(n, a, d, s=0., r=.05):
    n = int(n); x = t(n); e = np.minimum(1, x/max(a, 1e-4)); e *= s+(1-s)*np.exp(-np.maximum(0, x-a)/d); k = int(r*R); e[-k:] *= np.linspace(1, 0, k); return e
# accords : ré mineur, si bémol, fa, do
ACC = [(38, [62, 65, 69]), (34, [62, 65, 70]), (41, [60, 65, 69]), (36, [60, 64, 67])]; bar = 4*B
def nappe(i, k, g, coupe): 
    n = bar+int(.5*R); b, ns = ACC[k]
    for c, p in ((0, -.6), (1, .6)):
        y = sum(dents(hz(m), n, (-9+c*4, 0, 8-c*3)) for m in ns+[ns[0]+12])/4; y = filtre(y, coupe); e = np.minimum(1, t(n)/.35); e[-int(.5*R):] *= np.linspace(1, 0, int(.5*R)); pose(mus, y*e, i, g, p)
def corde(i, m, g, pan=0., d=.35, br=3200): n = int(1.1*R); y = filtre(dents(hz(m), n, (-4, 5))*.6+np.sin(2*np.pi*hz(m)*t(n))*.5, br); pose(mus, y*env(n, .003, d), i, g, pan)
def piano(i, m, g, pan=0.): n = int(3*R); x = t(n); y = sum(np.sin(2*np.pi*hz(m)*h*(1+.0004*h*h)*x)*np.exp(-x*(1.1+.9*h))/h**1.3 for h in range(1, 8)); pose(mus, y*np.minimum(1, x/.004), i, g, pan)
def basse(i, k, g): n = int(B*.48); y = filtre(dents(hz(ACC[k][0]), n, (0, 6))*.7+np.sin(2*np.pi*hz(ACC[k][0]-0)*t(n)), 420, o=3); pose(mus, y*env(n, .004, .25, .5, .02), i, g)
def kick(i, g=1.): n = int(.34*R); x = t(n); y = np.sin(2*np.pi*(48*x+(150/26)*(1-np.exp(-26*x))))*np.exp(-x*9); y[:200] += rng.normal(0, .25, 200)*np.linspace(1, 0, 200); pose(batt, y, i, g)
def clap(i, g=.62): n = int(.22*R); y = filtre(rng.normal(0, 1, n), (900, 6000), 'band'); e = np.exp(-t(n)*24); [e.__setitem__(slice(int(q*R), int(q*R)+300), 1.2) for q in (.0, .011, .022)]; pose(batt, y*e, i, g*.55)
def char(i, g=.12, d=60): n = int(.09*R); pose(batt, filtre(rng.normal(0, 1, n), 7500, 'high')*np.exp(-t(n)*d), i, g, .25)
def tom(i, m, g): n = int(.5*R); x = t(n); pose(batt, np.sin(2*np.pi*hz(m)*(x+.03*(1-np.exp(-22*x))))*np.exp(-x*7), i, g)
def monte(a, b, g=.3): n = im(b)-im(a); u = np.linspace(0, 1, n); y = rng.normal(0, 1, n); lo, hi = filtre(y, (400, 1800), 'band'), filtre(y, (2500, 9000), 'band'); y = lo*(1-u)+hi*u; pose(mus, y*u**2.4, im(a), g); x = np.cumsum(180*2**(2.4*u))/R; pose(mus, np.sin(2*np.pi*x)*u**3, im(a), g*.35)
def souffle(f, d=.55, g=.35, pan=(-.7, .7), h=(300, 2600)): n = int(d*R); u = np.linspace(0, 1, n); y = filtre(rng.normal(0, 1, n), h, 'band')*np.sin(np.pi*u)**2.2; p = pan[0]+(pan[1]-pan[0])*u; pose(sfx, np.stack([y*np.cos((p+1)*np.pi/4), y*np.sin((p+1)*np.pi/4)], 1)*1.4, im(f)-n//2, g)
def coup(f, g=.9): n = int(2.2*R); x = t(n); pose(sfx, np.sin(2*np.pi*(38*x+(90/14)*(1-np.exp(-14*x))))*np.exp(-x*2.3)+filtre(rng.normal(0, 1, n), 500)*np.exp(-x*7)*.8, im(f), g)
# ---- mesures : 0-6 intro, 6-21 vol, 21-25 radio coupée, 25-34 construction, 34-38 fin
for b in range(0, 6): nappe(b*bar, b % 4, .10+.012*b, 420+190*b)
for f, m in ((14, 62), (54, 57), (106, 65), (144, 60), (200, 69)): piano(im(f), m, .30); piano(im(f), m-12, .24); piano(im(f)+B//2, m+7, .10, .4)
for f in (54, 144): coup(f, .45)
for b in (2, 3, 4, 5):
    for q in range(8): corde(b*bar+q*B//2, ACC[b % 4][1][q % 3]+12, .035+.012*(b-2), -.4+.8*(q % 2), .16, 1500+500*(b-2))
monte(216, 282, .30)
def section(b0, b1, plein, mel=False):
    for b in range(b0, b1):
        k = b % 4; i = b*bar; nappe(i, k, .24, 2300+(1100 if plein else 0))
        for q in range(8): basse(i+q*B//2, k, .20 if q % 2 else .10)
        for q in range(16): corde(i+q*B//4, ACC[k][1][(q*2+q//4) % 3]+12+(12 if q % 8 == 6 else 0), .15, -.75 if q % 2 else .75, .15, 4200)
        for q in range(4): kick(i+q*B, .56)
        if plein: clap(i+B), clap(i+3*B)
        for q in range(8): char(i+q*B//2, .24 if q % 2 else .09, 42 if q % 2 else 80)
        if plein: [char(i+q*B//4, .075, 110) for q in range(16)]
        if mel:
            for q, d in ((0, 2), (3, 1), (6, 0), (8, 2), (11, 1), (13, 2)): corde(i+q*B//4, ACC[k][1][d]+24, .20, .1, .5, 5600)
section(6, 10, False); section(10, 16, True); section(16, 21, True, True)
for q in range(8): tom(21*bar-2*B+q*B//4, 50-q, .5)
# radio coupée : le rythme disparaît, un battement de coeur, puis ça remonte
for b in range(21, 25): nappe(b*bar, (0, 0, 1, 3)[b-21], .085, 520+260*(b-21)**2)
for q in range(16): kick(21*bar+B+q*B, .34) if q % 2 == 0 and q < 7 else None
for q in range(8, 15): kick(21*bar+q*B, .40+.03*(q-8))
for q in range(16): corde(23*bar+q*B//2, [62, 65, 69, 74][q % 4]+12, .04+.004*q, -.4 if q % 2 else .4, .2, 1400+160*q)
monte(1140, 1198, .32)
section(25, 29, True, True); section(29, 34, True, True)
for b in range(34, 38): nappe(b*bar, (0, 1, 2, 0)[b-34], .115, (1500, 1200, 1000, 800)[b-34])
for f, m in ((1642, 69), (1666, 65), (1692, 72), (1716, 69), (1740, 74), (1752, 69), (1764, 77)): piano(im(f), m, .30, .1); piano(im(f), m-12, .18, -.2)
piano(im(1740), 38, .55); piano(im(1740), 50, .45)
# ---- bruitages
vol, ret = np.loadtxt(S+'/video/vol.txt'), np.loadtxt(S+'/video/retour.txt')
def moteur(f0, lignes, col, pales, tr, g, pan=0., doppler=None):
    """Son d'hélice : fréquence de passage des pales tirée du régime calculé par le simulateur."""
    n = im(len(lignes)); u = np.interp(np.arange(n)/R*24, np.arange(len(lignes)), lignes[:, col].mean(1) if isinstance(col, list) else lignes[:, col]); f = u*tr*pales/60
    if doppler is not None: f = f*np.interp(np.linspace(0, 1, n), np.linspace(0, 1, len(doppler)), doppler)
    y = np.zeros(n)
    for d in (-.011, -.004, .003, .012): p = 2*np.pi*np.cumsum(f*(1+d))/R; y += sum(np.sin(h*p+rng.random()*6)/h**1.15 for h in (1, 2, 3, 4))
    y = y/6+filtre(rng.normal(0, 1, n), (500, 4500), 'band')*.55; e = np.clip(u, 0, 1)**1.6; k = int(.06*R); w = np.ones(n); w[:k] = np.linspace(0, 1, k); w[-k:] = np.linspace(1, 0, k); pose(sfx, filtre(y*e*w, 5200), im(f0), g, pan)
i_dec = int(np.argmax(-vol[:, 3] > .16)); i_cr = int(np.argmax(vol[:, 16] == 4)); i_pied = int(np.argmax((vol[:, 17] < .98) & (vol[:, 0] > 6))); i_ton = int(np.argmax(np.abs(vol[:, 18]) > 2.2)); i_loop = int(np.argmax((np.abs(vol[:, 20]) > 25) & (vol[:, 0] > 45))); i_sol = int(np.argmax((-ret[:, 3] < .125) & (ret[:, 0] > 95)))
L4 = [9, 10, 11, 12]
moteur(288, vol[i_dec-14:i_dec+82], L4, 3, 20500, .22); moteur(384, vol[i_pied-10:i_pied+62], L4, 3, 20500, .15); moteur(672, vol[i_cr-18:i_cr+90], L4, 3, 20500, .15); moteur(672, vol[i_cr-18:i_cr+90], 13, 3, 14500, .20, .2)
moteur(780, vol[i_cr+130:i_cr+190], 13, 3, 14500, .20); moteur(840, vol[i_ton-20:i_ton+64], 13, 3, 14500, .22, 0, [1.08, 1.05, .97, .92]); j = np.clip(i_loop-16+np.round(np.arange(84)*1.6).astype(int), 0, len(vol)-1); moteur(924, vol[j], 13, 3, 14500, .22, 0, [1.0, 1.06, .94, 1.07])
moteur(1200, ret[np.minimum(len(ret)-1, i_sol-78+np.arange(108))], L4, 3, 20500, .20)
def servo(f, n, g=.10, a=420, b=620): m = im(n); u = np.linspace(0, 1, m); x = np.cumsum(a+(b-a)*np.sin(np.pi*u))/R; y = np.sign(np.sin(2*np.pi*x))*.4+np.sin(4*np.pi*x)*.5+filtre(rng.normal(0, 1, m), 2500, 'high')*.12; e = np.minimum(1, np.minimum(u, 1-u)*14); pose(sfx, filtre(y*e, 3000), im(f), g)
def clic(f, g=.25, h=2400, pan=0.): n = int(.05*R); x = t(n); pose(sfx, (np.sin(2*np.pi*h*x)*np.exp(-x*160)+rng.normal(0, 1, n)*np.exp(-x*420)*.6+np.sin(2*np.pi*190*x)*np.exp(-x*70)*.8), im(f), g, pan)
servo(232, 34, .11, 330, 560); clic(266, .3); servo(394, 31, .10, 480, 640); clic(425, .35, 1700); servo(584, 26, .07); servo(642, 20, .07, 560, 430); servo(746, 14, .07, 560, 400)
v = np.random.default_rng(3).normal(0, 1, im(300)); v = filtre(v, (150, 700), 'band'); pose(sfx, v*(.6+.4*np.sin(2*np.pi*.23*t(len(v))))*np.minimum(1, np.minimum(np.arange(len(v)), len(v)-np.arange(len(v)))/(R*1.2)), 0, .10)
coup(288, 1.0); souffle(288, .8, .5)
for f in (384, 456, 576, 672, 780, 924, 1308, 1404, 1524): souffle(f, .5, .26)
souffle(1200, .7, .35); coup(1200, .8); coup(1632, .5); coup(1740, .9); souffle(862, .9, .30, (-1, 1), (250, 1600)); souffle(958, 1.6, .26, (1, -1), (200, 1400))
def gresil(a, b, g): n = im(b)-im(a); pose(sfx, filtre(rng.normal(0, 1, n), (700, 7000), 'band')*(rng.random(n//600+1).repeat(600)[:n]*.6+.4)*np.linspace(1, .3, n), im(a), g)
gresil(1008, 1018, .5); gresil(1102, 1114, .42); coup(1008, .7)
for k in range(5): n = int(.09*R); pose(sfx, np.sin(2*np.pi*880*t(n))*env(n, .004, .2, 1, .01), im(1062+k*9), .07)
for k in range(3): n = int(.16*R); pose(sfx, (np.sin(2*np.pi*440*t(n))+.5*np.sin(2*np.pi*466*t(n)))*env(n, .004, .2, 1, .02), im(1106+k*7), .12)
clic(1278, .7, 300); n = int(.35*R); pose(sfx, filtre(rng.normal(0, 1, n), 900)*np.exp(-t(n)*11), im(1278), .5)
x = 0                                                                        # imprimante : petits airs de moteurs pas à pas
for k in range(48): d = (1, 1, 2, 1, 3)[k % 5]; m = [74, 69, 77, 72, 81, 76][(k*5) % 6]; n = im(2); pose(sfx, filtre(np.sign(np.sin(2*np.pi*hz(m)*t(n)))*env(n, .003, .1, .7, .01), 2600), im(1308+k*2), .035, -.3+.6*(k % 2))
for k in range(9): clic(1404+119*(.05+.075*k+.13), .42, 1500+140*k, -.5+k/8)
for k in range(62):
    c = np.linspace(0, 1, 400); f = 1546+58*c[np.argmax(62*c*c*(3-2*c) >= k+1)]; n = int(.05*R); pose(sfx, np.sin(2*np.pi*hz(74+(k % 8)+k//16)*t(n))*np.exp(-t(n)*70), im(f), .05, -.4+.8*(k % 8)/7)
for k in range(56): clic(1528+k*.95, .05, 3200+400*(k % 3))
# ---- pompage du kick, réverbération, équilibre
duck = np.ones(N)
def creux(i): n = int(.30*R); duck[i:i+n] = np.minimum(duck[i:i+n], .38+.62*(np.arange(min(n, N-i))/n)**.8)
for b in list(range(6, 21))+list(range(25, 34)): [creux(b*bar+q*B) for q in range(4)]
n = int(2.4*R); ir = np.stack([filtre(rng.normal(0, 1, n), (250, 6500), 'band')*np.exp(-t(n)*2.7) for _ in (0, 1)], 1); ir /= np.sqrt((ir**2).sum(0)); rev = lambda x: np.stack([fftconvolve(x[:, c], ir[:, c])[:N] for c in (0, 1)], 1)
m = mus*duck[:, None]; mi, co = m.mean(1, keepdims=True), (m[:, :1]-m[:, 1:])/2; m = np.concatenate([mi+1.5*co, mi-1.5*co], 1); m = m+rev(m)*.30; s = sfx*1.12+rev(sfx)*.16; mix = m*.95+batt*.80+s*.85; mix[im(284):im(288)-200] *= .12; mix = np.stack([filtre(mix[:, c], 28, 'high') for c in (0, 1)], 1)
fin = im(1824); mix = mix[:fin]; k = int(1.6*R); mix[-k:] *= np.linspace(1, 0, k)[:, None]**1.4; mix = np.tanh(mix*1.25/np.percentile(np.abs(mix), 99.8)*.8); wavfile.write(sys.argv[1], R, (mix*.94*32767).astype(np.int16))
for a, b, nom in ((0, 288, 'intro'), (288, 1008, 'vol'), (1008, 1200, 'radio'), (1200, 1632, 'construction'), (1632, 1824, 'fin')): q = mix[im(a):im(b)]; print(f'{nom:13s} rms {20*np.log10(np.sqrt((q**2).mean())):6.1f} dB  crête {np.abs(q).max():.2f}')

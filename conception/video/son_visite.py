"""Musique calme et bruitages de la visite guidée (mêmes instruments que son.py). Usage : S=dossier python son_visite.py sortie.wav"""
import os, sys, re; ICI = os.path.dirname(os.path.abspath(__file__)); src = open(ICI+'/son.py').read(); T = 3372
tete = src[:src.index('# ---- mesures')].replace('1824/24*R', f'{T}/24*R'); exec(tete)
for n in ('def servo', 'def clic'): exec(re.search('^'+n+r'.*$', src, re.M)[0])
DUR = [144, 144, 144, 144, 120, 168, 144, 144, 168, 132, 132, 120, 132, 144, 120, 132, 120, 144, 168, 132]; D = [192]
for d in DUR: D.append(D[-1]+d)
nb = T//48+1
for b in range(nb):
    i = b*bar; k = b % 4; f = b*48; plein = 192 <= f < D[-1]; fort = plein and (b//8) % 2; nappe(i, k, .19 if plein else .15, 1500+500*fort if plein else 1100)
    if f < 96 or f >= T-96: continue
    for q in range(8):
        if plein or q % 2 == 0: corde(i+q*B//2, ACC[k][1][(q*2+q//3) % 3]+12+(12 if q == 5 and fort else 0), .085, -.5 if q % 2 else .5, .24, 2600+900*fort)
    if plein:
        for q in range(8): basse(i+q*B//2, k, .13 if q % 2 else .07)
        for q in range(4): kick(i+q*B, .30)
        for q in range(8): char(i+q*B//2, .11 if q % 2 else .04, 50)
        if fort: clap(i+B, .22), clap(i+3*B, .22)
for f, m in ((12, 62), (60, 69), (96, 65), (D[-1]+48, 69), (D[-1]+84, 72), (D[-1]+120, 74), (D[-1]+156, 77), (D[-1]+276, 74), (D[-1]+300, 69), (D[-1]+324, 62)): piano(im(f), m, .26, .1); piano(im(f), m-12, .16, -.2)
monte(120, 190, .14); coup(D[-1]+276, .6)
for j, d in enumerate(D): souffle(d+16, .9, .20, (-.5, .6), (250, 1700)); clic(d+34, .16, 1300+60*(j % 5)) if j < 20 else None; piano(im(d+24), ACC[(d//48) % 4][1][j % 3]+12, .13, .2)
def tourne(a, n, f0, f1, g):                              # hélice qui prend ses tours
    m = im(n); u = np.linspace(0, 1, m); f = f0+(f1-f0)*u**1.3; y = np.zeros(m)
    for d in (-.008, .003, .011): p = 2*np.pi*np.cumsum(f*(1+d))/R; y += sum(np.sin(h*p+rng.random()*6)/h**1.2 for h in (1, 2, 3))
    y = y/6+filtre(rng.normal(0, 1, m), (400, 3000), 'band')*.35; pose(sfx, filtre(y, 3800)*np.sin(np.pi*np.clip(u, 0, 1))**.7*u**.6, im(a), g, .3)
tourne(D[4]+30, 108, 60, 210, .13); tourne(D[16]+26, 112, 40, 150, .14); clic(D[3]+46, .18, 900); clic(D[4]-6, .25, 1500); clic(D[15]+46, .18, 800)
servo(D[5]+52, 26, .08, 330, 520); clic(D[5]+78, .28); servo(D[5]+92, 26, .08, 330, 520); clic(D[5]+118, .22)
for k in range(3): servo(D[6]+44+k*32, 22, .07, 420, 640)
for k in range(4): servo(D[17]+38+k*24, 16, .045, 380, 520)
servo(D[18]+62, 34, .08, 460, 620); clic(D[18]+96, .3, 1700); servo(D[18]+120, 30, .08, 460, 620); clic(D[18]+150, .3, 1700)
def bip(f, h, g=.05, d=.09): n = int(d*R); pose(sfx, np.sin(2*np.pi*h*t(n))*env(n, .004, .2, 1, .02), im(f), g, .3)
for k in range(4): bip(D[7]+44+k*9, 1150, .035, .04)
for k in range(10): bip(D[8]+40+k*4, hz(74+[0, 3, 7, 10, 12][k % 5]), .035, .05)
for k in range(3): bip(D[12]+42+k*10, 880, .05)
bip(D[13]+44, 660, .05, .16); bip(D[13]+52, 990, .05, .22)
for k in range(4): bip(D[-1]+46+k*36, hz((69, 72, 74, 77)[k]), .06, .2)
duck = np.ones(N)
for b in range(4, D[-1]//48):
    for q in range(4): i = b*bar+q*B; n = int(.28*R); duck[i:i+n] = np.minimum(duck[i:i+n], .62+.38*(np.arange(min(n, N-i))/n)**.8)
n = int(2.4*R); ir = np.stack([filtre(rng.normal(0, 1, n), (250, 6000), 'band')*np.exp(-t(n)*2.6) for _ in (0, 1)], 1); ir /= np.sqrt((ir**2).sum(0)); rev = lambda x: np.stack([fftconvolve(x[:, c], ir[:, c])[:N] for c in (0, 1)], 1)
m = mus*duck[:, None]; m = m+rev(m)*.34; s = sfx+rev(sfx)*.2; mix = m*.95+batt*.8+s*.95; mix = np.stack([filtre(mix[:, c], 28, 'high') for c in (0, 1)], 1)[:im(T)]
k = int(.4*R); mix[:k] *= np.linspace(0, 1, k)[:, None]; k = int(2.2*R); mix[-k:] *= np.linspace(1, 0, k)[:, None]**1.3; mix = np.tanh(mix*.9/np.percentile(np.abs(mix), 99.8)*.85); wavfile.write(sys.argv[1], R, (mix*.92*32767).astype(np.int16)); print('crête', np.abs(mix).max(), 'durée', len(mix)/R)

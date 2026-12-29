# Fabrique une vidéo 1080p à partir d'images, de textes et de schémas animés, avec une nappe sonore de synthèse.
import subprocess, wave, pathlib
import numpy as np
from PIL import Image, ImageDraw, ImageFont
W,H,FPS=1920,1080,24; FOND=(10,14,20); ENC=(240,244,248); GRIS=(160,172,186)
AV='/System/Library/Fonts/Avenir Next.ttc'
_f={}
def F(s,g=7):
    if (s,g) not in _f: _f[s,g]=ImageFont.truetype(AV,s,index=g)   # 0 gras, 2 demi, 7 normal
    return _f[s,g]
def sm(a,b,t): u=min(1,max(0,(t-a)/(b-a))); return u*u*(3-2*u)
_i={}
def img(p):
    if p not in _i:
        im=Image.open(p)
        if im.mode in('RGBA','LA','P'): im=im.convert('RGBA'); bg=Image.new('RGBA',im.size,(255,255,255,255)); bg.alpha_composite(im); im=bg
        _i[p]=im.convert('RGB')
    return _i[p]
def cadre(p,w,h,u,entier=False):
    """Recadre en remplissant w×h avec un lent zoom."""
    im=img(p); z=1.0+0.07*u
    if entier:
        k=min(w/im.width,h/im.height); im2=im.resize((int(im.width*k),int(im.height*k)),Image.LANCZOS)
        c=Image.new('RGB',(w,h),(255,255,255)); c.paste(im2,((w-im2.width)//2,(h-im2.height)//2)); return c
    k=max(w/im.width,h/im.height)*z; cw,ch=w/k,h/k; x=(im.width-cw)/2; y=(im.height-ch)/2
    return im.resize((w,h),Image.BICUBIC,box=(x,y,x+cw,y+ch))
class Toile:
    def __init__(s,fond): s.im=fond.convert('RGBA'); s.c=Image.new('RGBA',(W,H),(0,0,0,0)); s.d=ImageDraw.Draw(s.c)
    def txt(s,x,y,t,taille,col=ENC,a=1,g=7,anc='la'):
        if a>.01: s.d.text((x,y+(1-a)*18),t,font=F(taille,g),fill=(*col,int(255*a)),anchor=anc)
    def rend(s): s.im.alpha_composite(s.c); return s.im.convert('RGB')
def lignes(t,taille,larg,g=7):
    out=['']
    for m in t.split():
        e=(out[-1]+' '+m).strip()
        if F(taille,g).getlength(e)<=larg: out[-1]=e
        else: out.append(m)
    return out
def dessine(sc,t,D,acc):
    typ=sc['type']; u=t/D; a=lambda q:sm(q,q+.5,t)*(1-sm(D-.35,D,t))
    noir=Image.new('RGB',(W,H),FOND)
    if typ=='titre':
        fond=Image.blend(cadre(sc['image'],W,H,u),noir,.45) if sc.get('image') else noir; c=Toile(fond)
        c.txt(W/2,430,sc['titre'],sc.get('taille',120),ENC,a(.2),0,'mm')
        for i,l in enumerate(lignes(sc['sous'],40,1500)): c.txt(W/2,560+i*56,l,40,ENC,a(.7),7,'mm')
    elif typ=='image':
        c=Toile(cadre(sc['image'],W,H,u)); d=ImageDraw.Draw(c.im)
        deg=Image.new('L',(1,H),0)
        for y in range(H): deg.putpixel((0,y),int(235*sm(H*.52,H*.93,y)))
        v=Image.new('RGBA',(W,H),(*FOND,0)); v.putalpha(deg.resize((W,H))); c.im.alpha_composite(v)
        c.txt(100,830,sc['titre'],70,ENC,a(.3),0)
        for i,l in enumerate(lignes(sc.get('sous',''),36,1700)): c.txt(102,928+i*46,l,36,(214,222,231),a(.7))
    elif typ=='fiche':
        c=Toile(noir); c.im.paste(cadre(sc['image'],900,880,u,sc.get('entier',False)),(940,100))
        y=110
        for l in lignes(sc['titre'],60,780,0): c.txt(90,y,l,60,ENC,a(.2),0); y+=74
        c.d.rectangle((92,y+12,92+int(160*sm(.3,1,t)),y+18),fill=(*acc,255)); y+=70
        for i,(k,v) in enumerate(sc['lignes']):
            q=.7+.35*i; c.txt(92,y,k,27,GRIS,a(q))
            for l in lignes(v,36,790,2): y+=40 if l else 0; c.txt(92,y,l,36,ENC,a(q+.1),2)
            y+=72
    elif typ=='chiffres':
        c=Toile(Image.blend(cadre(sc['image'],W,H,u),noir,.8) if sc.get('image') else noir)
        c.txt(110,110,sc['titre'],64,ENC,a(.2),0); n=len(sc['valeurs']); col=(n+1)//2 if n>3 else n
        for i,(v,l) in enumerate(sc['valeurs']):
            x=110+(i%col)*(1700//col); y=350+(i//col)*300; q=.6+.3*i
            tv=104
            while F(tv,0).getlength(v)>1700//col-50: tv-=6
            c.txt(x,y,v,tv,acc,a(q),0)
            for j,s in enumerate(lignes(l,32,1700//col-60)): c.txt(x+4,y+140+j*42,s,32,ENC,a(q+.2))
        if sc.get('note'): c.txt(110,990,sc['note'],28,GRIS,a(1.5))
    elif typ=='flux':
        c=Toile(noir); c.txt(110,110,sc['titre'],64,ENC,a(.2),0); c.txt(112,200,sc.get('sous',''),34,GRIS,a(.4))
        B=sc['blocs']; n=len(B); parligne=3 if n>4 else n; bw=(1700-(parligne-1)*70)//parligne; nl=(n+parligne-1)//parligne
        for i,(ti,de) in enumerate(B):
            x=110+(i%parligne)*(bw+70); y=(420 if nl==1 else 330)+(i//parligne)*330; q=.7+.55*i; al=a(q)
            if al>.01:
                c.d.rounded_rectangle((x,y,x+bw,y+260),22,fill=(20,28,40,int(255*al)),outline=(*acc,int(255*al)),width=3)
                tt=44
                while F(tt,2).getlength(ti)>bw-40: tt-=2
                c.txt(x+bw/2,y+62,ti,tt,ENC,al,2,'mm')
                for j,s in enumerate(lignes(de,28,bw-50)[:4]): c.txt(x+bw/2,y+130+j*38,s,28,GRIS,al,7,'mm')
                if i%parligne<parligne-1 and i<n-1: c.d.polygon([(x+bw+18,y+108),(x+bw+54,y+130),(x+bw+18,y+152)],fill=(*acc,int(255*al)))
    c.d.rectangle((0,H-6,int(W*sc['_av']),H),fill=(*acc,200))
    return c.rend()
def son(chemin,duree,debuts):
    S=44100; n=int(duree*S); L=np.zeros((n,2)); rng=np.random.default_rng(3)
    AC=[(110,164.8,246.9,329.6),(87.3,174.6,261.6,349.2),(130.8,196,293.7,329.6),(98,146.8,246.9,392)]
    pas=8.0
    for k in range(int(duree/pas)+1):
        i=int(k*pas*S); m=min(n-i,int((pas+1.5)*S))
        if m<=0: break
        x=np.arange(m)/S; e=np.clip(x/2,0,1)*np.clip((m/S-x)/2,0,1)
        for j,f in enumerate(AC[k%4]):
            for c,d in enumerate((-.3,.3)): L[i:i+m,c]+=np.sin(2*np.pi*(f+d)*x+j)*e*.05/(1+j*.3)
    for j,t in enumerate(debuts):
        i=int((t+.2)*S); m=min(n-i,int(2.2*S))
        if m>0: x=np.arange(m)/S; y=np.sin(2*np.pi*(587.3,740,880,987.8)[j%4]*x)*np.exp(-x*2.6)*np.clip(x/.005,0,1)*.07; L[i:i+m]+=y[:,None]
    r=int(2*S); L[:r]*=np.linspace(0,1,r)[:,None]; L[-r:]*=np.linspace(1,0,r)[:,None]
    w=wave.open(chemin,'wb'); w.setnchannels(2); w.setsampwidth(2); w.setframerate(S); w.writeframes((np.clip(L,-1,1)*32767).astype('<i2').tobytes()); w.close()
def construire(sortie,scenes,acc,controle=None):
    """scenes = liste de dict {type, duree, ...}. controle = chemin d'une planche-contact pour relecture."""
    sortie=pathlib.Path(sortie); sortie.parent.mkdir(parents=True,exist_ok=True)
    total=sum(s['duree'] for s in scenes); debuts=list(np.cumsum([0]+[s['duree'] for s in scenes])[:-1])
    wav=str(sortie.with_suffix('.wav')); son(wav,total,debuts)
    ff=subprocess.Popen(['ffmpeg','-v','error','-y','-f','rawvideo','-pix_fmt','rgb24','-s',f'{W}x{H}','-r',str(FPS),'-i','-','-i',wav,'-c:v','libx264','-preset','medium','-crf','22','-pix_fmt','yuv420p','-c:a','aac','-b:a','128k','-shortest','-movflags','+faststart',str(sortie)],stdin=subprocess.PIPE)
    fait=0; vignettes=[]
    for s in scenes:
        N=int(s['duree']*FPS)
        for i in range(N):
            s['_av']=(fait+i/FPS)/total; im=dessine(s,i/FPS,s['duree'],acc)
            f=sm(0,.35,i/FPS)*(1-sm(s['duree']-.3,s['duree'],i/FPS))
            if f<.999: im=Image.blend(Image.new('RGB',(W,H),FOND),im,f)
            if i==int(N*.8): vignettes.append(im.resize((480,270)))
            ff.stdin.write(im.tobytes())
        fait+=s['duree']
    ff.stdin.close(); ff.wait(); pathlib.Path(wav).unlink()
    if controle:
        pl=Image.new('RGB',(480*3,270*((len(vignettes)+2)//3)),'white')
        for i,v in enumerate(vignettes): pl.paste(v,(480*(i%3),270*(i//3)))
        pl.save(controle)
    print(sortie.name,round(total),'s',sortie.stat().st_size//1000000,'Mo')

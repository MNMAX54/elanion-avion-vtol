# Met en page un document illustré (HTML -> PDF avec Chrome), sommaire paginé.
import os, sys, subprocess, pathlib, re
CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
def css(acc, titre):
    return f'''@page{{size:A4;margin:18mm 17mm;@bottom-left{{content:"{titre}";font:8pt "Avenir Next";color:#7b8694}}@bottom-right{{content:counter(page);font:8.5pt "Avenir Next";color:#55606e}}}}
@page couv{{margin:0;@bottom-left{{content:none}}@bottom-right{{content:none}}}}
*{{box-sizing:border-box}}html{{-webkit-print-color-adjust:exact}}body{{margin:0;font:10pt/1.52 "Avenir Next";color:#18202b}}
.couv{{page:couv;width:210mm;height:296mm;position:relative;background:#0b0f15;color:#fff;overflow:hidden;break-after:page}}
.couv img{{position:absolute;left:0;bottom:0;width:100%;height:190mm;object-fit:cover}}
.couv h1{{position:absolute;left:18mm;top:28mm;right:12mm;margin:0;font:600 44pt/1.05 "Avenir Next";letter-spacing:.04em}}
.couv p{{position:absolute;left:19mm;top:74mm;right:30mm;margin:0;font-size:14pt;color:#d6dee7}}
.couv small{{position:absolute;left:19mm;bottom:10mm;font-size:9pt;background:#0b0f15cc;padding:2mm 3mm;border-radius:2mm}}
.som{{break-after:page}}.som h1{{font-size:24pt}}.som a{{display:flex;gap:2mm;color:inherit;text-decoration:none;font-size:11.5pt;margin-top:3.5mm}}.som i{{flex:1;border-bottom:1px dotted #b7c0ca;transform:translateY(-1.5mm)}}
section{{break-before:page}}h1{{font:600 24pt/1.15 "Avenir Next";margin:0 0 3mm}}.chapo{{font-size:12pt;color:#55606e;border-bottom:2px solid {acc};padding-bottom:4mm;margin:0 0 6mm}}
h2{{font-size:13.5pt;margin:6mm 0 2mm;break-after:avoid}}p{{margin:0 0 2.8mm}}li{{margin-bottom:1mm}}li::marker{{color:{acc}}}
code{{font:8.6pt Menlo;background:#f0f3f6;padding:.2mm .8mm;border-radius:1mm}}
table{{width:100%;border-collapse:collapse;font-size:9pt;margin:2mm 0 4mm}}th{{text-align:left;border-bottom:1.4px solid #18202b;font-size:8.4pt;color:#55606e;padding:1mm 2mm 1mm 0}}td{{border-bottom:1px solid #e1e6eb;padding:1.4mm 2mm 1.4mm 0;vertical-align:top}}tr{{break-inside:avoid}}
figure{{margin:3mm 0 5mm;break-inside:avoid}}figure img{{display:block;max-width:100%;max-height:120mm;margin:auto;border-radius:2mm}}figcaption{{font-size:8.3pt;color:#55606e;margin-top:1.5mm}}
.duo{{display:grid;grid-template-columns:1fr 1fr;gap:4mm;break-inside:avoid}}.duo img{{width:100%;height:62mm;object-fit:cover}}
.tuiles{{display:grid;grid-template-columns:repeat(4,1fr);gap:3mm;margin:2mm 0 5mm;break-inside:avoid}}.tuiles div{{border-top:2px solid {acc};padding-top:2mm}}.tuiles b{{display:block;font-size:14pt}}.tuiles span{{font-size:8.3pt;color:#55606e}}
.note{{border-left:3px solid {acc};background:#f4f6f9;padding:3mm 4mm;margin:3mm 0 4mm;break-inside:avoid;font-size:9.3pt}}
.flux{{display:flex;align-items:stretch;gap:1.5mm;margin:3mm 0 5mm;break-inside:avoid}}.flux div{{flex:1;border:1px solid #c3cad3;border-radius:2mm;padding:2.5mm;text-align:center;font-size:8.4pt;color:#55606e}}.flux b{{display:block;color:#18202b;font-size:9.6pt}}.flux i{{align-self:center;color:{acc};font-style:normal}}'''
n=[0]
def fig(src, leg):
    n[0]+=1; return f'<figure><img src="{src}"><figcaption><b>Figure {n[0]}.</b> {leg}</figcaption></figure>'
def duo(a,b,leg): 
    n[0]+=1; return f'<figure><div class="duo"><img src="{a}"><img src="{b}"></div><figcaption><b>Figure {n[0]}.</b> {leg}</figcaption></figure>'
def tab(h, rows): return '<table><thead><tr>'+''.join(f'<th>{c}</th>' for c in h)+'</tr></thead>'+''.join('<tr>'+''.join(f'<td>{c}</td>' for c in r)+'</tr>' for r in rows)+'</table>'
def tuiles(*t): return '<div class="tuiles">'+''.join(f'<div><b>{a}</b><span>{b}</span></div>' for a,b in t)+'</div>'
def flux(*t): return '<div class="flux">'+'<i>▶</i>'.join(f'<div><b>{a}</b>{b}</div>' for a,b in t)+'</div>'
def note(t): return f'<div class="note">{t}</div>'
def p(*t): return ''.join(f'<p>{x}</p>' for x in t)
def ul(*t): return '<ul>'+''.join(f'<li>{x}</li>' for x in t)+'</ul>'
def h2(t): return f'<h2>{t}</h2>'
def construire(sortie, racine, titre, sous, couv, pied, acc, chapitres):
    """chapitres = [(titre, chapo, html)] ; les images sont relatives à la racine du dépôt."""
    racine=pathlib.Path(racine).resolve(); tmp=racine/'_doc.html'; sortie=pathlib.Path(sortie).resolve()
    def page(pg):
        som=''.join(f'<a href="#c{i}"><span>{i}. {c[0]}</span><i></i><span>{pg.get(i,"")}</span></a>' for i,c in enumerate(chapitres,1))
        corps=''.join(f'<section><h1 id="c{i}">{i}. {t}</h1><p class="chapo">{s}</p>{h}</section>' for i,(t,s,h) in enumerate(chapitres,1))
        return f'<!DOCTYPE html><html lang="fr"><meta charset="utf-8"><title>{titre}</title><style>{css(acc,pied)}</style><div class="couv"><img src="{couv}"><h1>{titre}</h1><p>{sous}</p><small>{pied}</small></div><div class="som"><h1>Sommaire</h1>{som}</div>{corps}</html>'
    def imprime(pg):
        tmp.write_text(page(pg))
        subprocess.run([CHROME,'--headless=new','--no-pdf-header-footer','--generate-pdf-document-outline',f'--print-to-pdf={sortie}',tmp.as_uri()],check=True,capture_output=True,timeout=240)
    imprime({})
    try:
        import fitz; d=fitz.open(sortie); pg={}
        for i,c in enumerate(chapitres,1):
            cible=f'{i}. {c[0]}'
            for k in range(2,d.page_count):
                if cible in d[k].get_text(): pg[i]=k+1; break
        imprime(pg); print('pages',d.page_count)
    except ImportError: print('sans numéros de page au sommaire')
    tmp.unlink()

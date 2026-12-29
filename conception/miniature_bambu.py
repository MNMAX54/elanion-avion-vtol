"""Projet Bambu Studio de la miniature : 2 plateaux (blanc, noir), découpés pour la P2S. Usage : python3 miniature_bambu.py dossier [profil nom]"""
import json, os, re, subprocess, sys, glob
d = os.path.abspath(sys.argv[1]); os.chdir(d); R = '/Applications/BambuStudio.app/Contents/Resources/profiles/BBL'; T = os.environ['S']+'/work/bambu'; os.makedirs(T, exist_ok=True)
def plat(dossier, nom, **plus):
    """Rassemble un profil et tout ce dont il hérite."""
    f = f'{R}/{dossier}/{nom}.json'; j = json.load(open(f)); b = plat(dossier, j['inherits']) if j.get('inherits') else {}
    for i in j.get('include', []): b.update({k: v for k, v in json.load(open(f'{R}/{dossier}/{i}.json')).items() if k not in ('name', 'type', 'from', 'instantiation')})
    b.update(j); b.update(plus); return b
def ecrit(n, j): j['from'] = 'system'; json.dump(j, open(f'{T}/{n}.json', 'w')); return f'{T}/{n}.json'
m = ecrit('machine', plat('machine', 'Bambu Lab P2S 0.4 nozzle')); p = ecrit('process', plat('process', '0.12mm High Quality @BBL P2S', enable_support='0', brim_type='auto_brim', wall_loops='3', sparse_infill_density='12%', enable_prime_tower='0'))
fil = [ecrit(n, plat('filament', 'Generic PLA @BBL P2S', filament_colour=[c])) for n, c in (('blanc', '#FFFFFF'), ('noir', '#161616'))]
if len(sys.argv) > 2: COUL, PROC, NOM = ['stl'], sys.argv[2], sys.argv[3]                 # petite version : un plateau, une couleur
else: COUL, PROC, NOM = ['blanc', 'noir'], None, 'ELANION-miniature'
if PROC: p = ecrit('process', plat('process', PROC, enable_support='0', brim_type='auto_brim', wall_loops='2', sparse_infill_density='10%', enable_prime_tower='0')); fil = fil[:1]
plaques = []
for i, c in enumerate(COUL):
    O = []
    for f in sorted(glob.glob(f'{c}/*.stl')): n = int((re.search(r'_x(\d)\.stl$', f) or [0, 1])[1]); O.append(dict(path=os.path.join(d, f), count=n, filaments=[i+1]))
    plaques.append(dict(plate_name=c, need_arrange=True, objects=O))
json.dump(dict(plates=plaques), open(f'{T}/liste.json', 'w'), indent=1)
b = '/Applications/BambuStudio.app/Contents/MacOS/BambuStudio'
def lance(s, o): return subprocess.run([b, '--load-settings', f'{m};{p}', '--load-filaments', ';'.join(fil), '--load-assemble-list', f'{T}/liste.json', '--curr-bed-type', 'Textured PEI Plate', '--outputdir', d]+(['--slice', '0'] if s else [])+['--export-3mf', o], capture_output=True, text=True)
for s, o in ((True, NOM+'.gcode.3mf'), (False, NOM+'-projet.3mf')): q = lance(s, o); print(o, q.returncode); s and print([(round(w['main_predication']/60), round(w['total_predication']/60), 'min', w['filaments'][0]['total_used_g'], 'g') for w in json.load(open('result.json'))['sliced_plates']])

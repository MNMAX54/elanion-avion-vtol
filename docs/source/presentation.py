#!/usr/bin/env python3
"""Refait le document PDF et la vidéo technique.  python3 docs/source/presentation.py [pdf|video]"""
import sys, pathlib
from pdf import *
import video
R=pathlib.Path(__file__).resolve().parents[2]; A='#c2571a'
def r(n): return f'rendus/{n}.png'
def pdf():
    C=[
('L’avion en une page','Un avion imprimé en 3D qui décolle à la verticale, vole sur ses ailes et revient tout seul.',
 tuiles(('1,24 m','d’envergure'),('2 295 g','avec les deux batteries (estimé)'),('4 + 1','hélices, et 9 servos'),('404 €','de pièces, hors filament, radio et chargeur'))
 +p('Un multicoptère décolle n’importe où mais vide vite sa batterie. Un avion va loin mais demande une piste. ÉLANION fait les deux : quatre hélices cachées dans l’aile le soulèvent, puis une hélice arrière le pousse et les volets se referment.')
 +fig(r('croisiere'),'En vol d’avion : les volets sont fermés, l’aile est lisse.')
 +note('<b>Où en est le projet.</b> Tout a été vérifié par le calcul : encombrement, collisions, centrage, stabilité, vol simulé. <b>Rien n’a encore été imprimé, câblé ni volé.</b>')),
('Comment il vole','Quatre temps : décoller, basculer, voler, se poser.',
 flux(('Stationnaire','4 hélices à travers l’aile'),('Transition','environ 5 s'),('Croisière','au-delà de 45 km/h'),('Atterrissage','vertical, pieds sortis'))
 +fig(r('envol'),'Au décollage, les lamelles sont ouvertes dessus et dessous.')
 +h2('Décoller')+p('Les lamelles s’ouvrent. Quatre hélices de 5 pouces aspirent l’air à travers l’aile et portent tout l’avion.')
 +h2('Basculer')+p('L’hélice arrière pousse. Avec la vitesse, l’aile porte de plus en plus et le programme soulage les quatre hélices.')
 +h2('Voler')+p('Les quatre moteurs s’arrêtent et les volets se referment. Dans le simulateur, le courant tombe de 42 à 5 A.')
 +h2('Se poser')+p('Les volets se rouvrent, les hélices reprennent le poids, les pieds ressortent et l’avion descend à la verticale.')),
('La forme de l’aile','Une aile volante à profil autostable, sans queue horizontale.',
 tab(['Grandeur','Valeur'],[['Surface','0,437 m²'],['Envergure','1,24 m'],['Corde aérodynamique moyenne','41 cm'],['Flèche','tangente 0,84 (40°)'],['Vrillage en bout d’aile','−3°'],['Épaisseur relative','12,6 % au centre, 10 % au bout'],['Marge de stabilité calculée','4,5 %']])
 +p('La cambrure à bord de fuite relevé (réflexe) donne la stabilité sans queue. Toutes les cotes sont dans <code>conception/forme.py</code>, qui sert à la fois au calcul aérodynamique, à la CAO, aux images et à la simulation.')
 +duo(r('dos'),r('ventre'),'Dessus et dessous.')
 +note('Plusieurs réglages d’aile (centre de gravité avancé, bord de fuite plus relevé, plus de vrillage, bouts plus larges) ont été essayés sur des milliers de vols simulés. Aucun ne faisait mieux que l’aile d’origine.')),
('Dans la soufflerie','Essais numériques avec AéroLab.',
 fig('essais/pression.png','Pression sur la peau.')+fig('essais/tourbillons.png','Tourbillons derrière l’aile.')+fig('essais/contraintes.png','Contraintes dans la matière.')
 +note('Les parois sont très fines pour ce calcul : ces chiffres sont des ordres de grandeur.')),
('Les volets et les cassettes','Le cœur mécanique de l’avion.',
 p('Chaque trou de l’aile reçoit une cassette : 12 lamelles, un conduit et un moteur. Un seul servo ouvre le dessus et le dessous grâce à un bras double. La cassette se monte et se teste sur la table avant d’être glissée dans l’aile.')
 +fig(r('cassette'),'Une cassette éclatée.')+fig(r('volets'),'Les lamelles ouvertes.')
 +p('Les 48 lamelles font 0,9 mm d’épaisseur et sont toutes différentes. Une nervure cachée dessous les rend quatre fois plus raides.')
 +h2('Les pieds rentrants')+p('Chaque jambe est une lame qui bouche elle-même son logement. En automatique, les pieds rentrent au-dessus de 9 m et ressortent avant l’atterrissage.')),
('Ce qu’il y a dedans','Batteries à l’avant, contrôleur au centre de gravité.',
 fig(r('interieur'),'Vue à travers la coque.')+fig(r('eclate'),'Vue éclatée.')
 +p('Les deux batteries 4S sont dans le nez pour équilibrer le moteur arrière. L’avion complet doit tenir en équilibre sur deux doigts sous le longeron principal, à 5 mm près.')),
('L’impression','40 fichiers STL, déjà orientés, qui tiennent dans 250 × 250 × 250 mm.',
 tab(['Dossier','Matière','Pièces','Poids estimé'],[['1-LW-ASA','ASA allégé','aile, fuselages, trappes, élevons, dérives, conduits hauts, lamelles','849 g'],['2-ASA','ASA','bloc moteur, conduits bas, support du contrôleur','165 g'],['3-PETG','PETG','pieds, berceaux, petites pièces mobiles','107 g'],['4-TPU','TPU','semelles','3 g']])
 +tab(['Réglage','Valeur'],[['Hauteur de couche','0,20 mm'],['Parois','1 sur l’aile, les élevons et les dérives ; 2 ailleurs'],['Remplissage','3 % sur l’aile à 100 % sur les lamelles'],['Vitesse du LW-ASA','50 à 60 mm/s'],['Temps total','environ 80 h (calcul)']])
 +p('L’ASA remplace le PLA pour que la coque ne ramollisse pas dans une voiture au soleil. L’imprimante doit être fermée et la pièce aérée.')),
('L’électronique','Un Raspberry Pi Pico 2 comme cerveau.',
 flux(('Radio ELRS','manches et interrupteurs'),('Capteurs','gyro, baromètre, pitot, GPS, boussole, capteur optique'),('Pico 2','programme de vol'),('Sorties','2 ESC, 9 servos'))
 +tab(['Broches','Branchement'],[['GP0, GP1','récepteur ELRS'],['GP2 à GP5','ESC 4-en-1, moteurs de l’aile (DShot300)'],['GP6','ESC de l’hélice arrière'],['GP7','capteur optique MTF-01P'],['GP8 à GP11','servos de volets'],['GP12, GP13','servos d’élevons'],['GP14, GP15, GP22','servos de pieds'],['GP16 à GP19','gyroscope ICM-42688-P (SPI)'],['GP20, GP21','baromètre, pitot, boussole (I²C)'],['GP26','mesure de la batterie'],['GP27, GP28','GPS M10']])
 +p('Le détail et les contrôles au voltmètre à faire avant de brancher le Pico sont dans <code>2-electronique/cablage.md</code>.')),
('Le programme de vol','Écrit en Rust : le même code vole dans l’avion, dans les essais et dans la page web.',
 flux(('Sol','désarmé ou armé'),('Stationnaire','mode drone'),('Transition','bascule'),('Croisière','mode avion'),('Retour','vers le départ'))
 +p('Le cœur du programme (<code>3-logiciel/noyau</code>) ne connaît ni la carte ni le simulateur : on lui donne des mesures, il rend des commandes. Un cœur du processeur fait 1 000 calculs de vol par seconde, l’autre s’occupe de la radio, des capteurs et de l’USB.')
 +tab(['Module','Rôle'],[['vol.rs','le pilote : états, régulation, voltige, retour'],['attitude.rs','orientation de l’avion'],['position.rs, flux.rs, gps.rs','tenir sa place et revenir'],['melangeur.rs','répartir l’effort entre les moteurs'],['batterie.rs','surveiller l’autonomie'],['dshot.rs, crsf.rs','parler aux moteurs et à la radio']])
 +p('89 essais automatiques : 57 font voler un avion simulé, avec ou sans panne, et 32 vérifient des morceaux du programme.')),
('Les résultats en simulation','Mesurés avec des capteurs volontairement bruités. En vrai, compter moins.',
 tab(['Mesure','Résultat simulé'],[['Dérive en 1 min, vent 3 m/s, avec capteur optique','0,5 m'],['Dérive en 1 min sans capteur optique','200 m'],['Vol gaz au minimum / mi-gaz / gaz à 80 %','63 / 46 / 21 min'],['Vitesse moyenne correspondante','51 / 56 / 79 km/h'],['Stationnaire','6 à 8 min'],['Retour automatique après perte radio','158 essais sur 160 à moins de 8 m'],['Limite de vent en stationnaire','5 m/s (18 km/h)']])
 +p('Les deux retours hors cible ont eu lieu par vent de 6 m/s : l’avion s’est posé debout, à 18 et 30 m du départ.')),
('Ce qui reste à faire','Avant le premier vol.',
 ul('Imprimer, puis peser une pièce témoin et l’avion fini.','Peser la poussée de chaque cassette (au moins 1,1 kg, hypothèse de 11,5 N par hélice).','Refaire le programme au vrai poids : à 10 % près, la bascule rate dix fois plus souvent.','Essais de charge des ailes et de chute des pieds.','Essais dans l’ordre : attaché à 30 cm, stationnaire, retour, transition, voltige.')
 +note('Cinq hélices peuvent couper un doigt : hélices retirées pour tout réglage. En France, au-dessus de 250 g : enregistrement sur AlphaTango et formation en ligne ; au-dessus de 800 g, signalement électronique.')
 +p('Dessin original inspiré du principe vu sur le NF-S01 de Casuir, sans lien avec cette société.')),
    ]
    construire(R/'docs/ELANION-document-technique.pdf',R,'ÉLANION','Document technique de l’avion à décollage vertical',r('envol'),'ÉLANION · version 2 · décembre 2026 · non encore fabriqué',A,C)
def film():
    a=(232,122,62); I=lambda n:str(R/f'rendus/{n}.png'); E_=lambda n:str(R/f'essais/{n}.png')
    S=[dict(type='titre',duree=6,titre='ÉLANION',sous='La technique : aile, mécanique, électronique, programme de vol',image=I('croisiere')),
    dict(type='image',duree=7,image=I('envol'),titre='Deux machines dans une aile',sous='Quatre hélices pour décoller, une pour avancer.'),
    dict(type='fiche',duree=9,titre='Une aile volante',image=I('dos'),lignes=[('Envergure et surface','1,24 m · 0,437 m²'),('Profil','autostable, à bord de fuite relevé'),('Vrillage en bout','−3°'),('Marge de stabilité calculée','4,5 %')]),
    dict(type='image',duree=7,image=E_('tourbillons'),titre='Soufflerie numérique',sous='Essais dans AéroLab : des ordres de grandeur, pas des mesures.'),
    dict(type='fiche',duree=9,titre='La cassette',image=I('cassette'),lignes=[('Dans chaque trou','12 lamelles, un conduit, un moteur'),('Commande','un seul servo ouvre dessus et dessous'),('Lamelles','0,9 mm, avec nervure de raideur'),('Montage','testée sur la table avant la pose')]),
    dict(type='image',duree=7,image=I('interieur'),titre='Le centrage',sous='Batteries dans le nez, contrôleur au centre de gravité, à 5 mm près.'),
    dict(type='flux',duree=9,titre='L’électronique',sous='Un Raspberry Pi Pico 2 comme cerveau',blocs=[('Radio','récepteur ELRS'),('Capteurs','gyro, baromètre, pitot, GPS, boussole, œil optique'),('Pico 2','programme en Rust, 1 000 calculs par seconde'),('ESC','4 moteurs d’aile + 1 hélice arrière, DShot300'),('9 servos','volets, élevons, pieds'),('Énergie','deux batteries 4S en parallèle, BEC 5 V')]),
    dict(type='flux',duree=9,titre='Le programme de vol',sous='Le même code vole dans l’avion, dans les essais et dans la page web',blocs=[('Sol','désarmé puis armé'),('Stationnaire','il tient sa place'),('Transition','environ 5 s'),('Croisière','les 4 moteurs s’arrêtent'),('Retour','radio perdue : il rentre')]),
    dict(type='chiffres',duree=9,titre='En simulation',image=I('sol'),valeurs=[('63 min','de vol, gaz au minimum'),('0,5 m','de dérive en 1 min avec 3 m/s de vent'),('158/160','retours posés à moins de 8 m'),('42 à 5 A','du stationnaire au vol d’avion'),('89','essais automatiques réussis'),('2 295 g','masse estimée')],note='Calculs et simulation. En vrai, compter moins.'),
    dict(type='image',duree=7,image=I('eclate'),titre='40 fichiers à imprimer',sous='LW-ASA, ASA, PETG et TPU, environ 80 h d’impression.'),
    dict(type='titre',duree=7,titre='Prochaine étape',taille=90,sous='Imprimer, peser, puis essayer attaché à 30 cm du sol. Rien n’a encore volé.',image=I('arriere'))]
    video.construire(R/'docs/video/ELANION-technique.mp4',S,a,controle='/private/tmp/claude-501/s/149755549618/scratchpad/el_v.jpg')
if __name__=='__main__':
    q=sys.argv[1:] or ['pdf','video']
    if 'pdf' in q: pdf()
    if 'video' in q: film()

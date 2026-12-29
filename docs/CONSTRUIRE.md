# Construire ÉLANION, version 2

La présentation du projet est dans le [README](../README.md). Les chemins ci-dessous partent de la racine du dépôt.

Copie améliorée de l'avion. Vu de l'extérieur, il est identique à l'original : plusieurs réglages d'aile ont été essayés sur des milliers de
vols simulés, aucun ne faisait mieux.

**Ce qui change**
- Matières : LW-ASA à la place du LW-PLA, ASA pour ce qui porte les moteurs. La coque ne ramollit plus dans une voiture au soleil. Mais n'y laisse
  **jamais les batteries**, et vérifie ensuite les points de colle chaude des cassettes.
- Lamelles des volets : une nervure cachée dessous les rend quatre fois plus raides. Une lamelle arrière qui frottait sur sa barre est corrigée.
- Batterie 4 mm plus en arrière, GPS éloigné des batteries, un vrai passage de sangle sous chaque batterie.
- Programme de vol entièrement relu et corrigé, puis réglé pour la nouvelle masse : 2 295 g au lieu de 2 317. L'ancien n'aurait fait tourner aucun
  moteur (une horloge mal calculée) : n'installe aucun fichier `elanion.uf2` d'avant le 28 décembre 2026.
- Trois modes de pilotage (28 décembre) : manuel, assisté, économique. Voir plus bas.

La notice complète est `ELANION.html` (à ouvrir dans Chrome ou Safari), et `2-electronique/cablage.md` contient les contrôles au voltmètre à faire
**avant** de brancher le Pico.

## 1. Acheter

Prends la liste de la notice. Ajoute deux sangles velcro de 15 mm, de la mousse, un peson, un testeur de servo et les bobines du
tableau.

| Dossier | Matière | Poids estimé | Pièces | Profil Bambu Studio |
|---|---|---|---|---|
| `1-imprimer/1-LW-ASA` | LW-ASA | 849 g | aile, fuselages, trappes, élevons, dérives, conduits hauts, volets | Bambu ASA-Aero |
| `1-imprimer/2-ASA` | ASA | 165 g | bloc moteur, 4 conduits bas, support du contrôleur | Bambu ASA |
| `1-imprimer/3-PETG` | PETG | 107 g | pieds, berceaux, petites pièces mobiles | celui de la notice |
| `1-imprimer/4-TPU` | TPU | 3 g | semelles | celui de la notice |

Le LW-ASA de colorFabb est annoncé à 96 °C (ramollissement), l'ASA Aero de Bambu à 80 °C : le premier supporte mieux une voiture au soleil.
Compte des ratés : prévois au moins 1,2 kg de LW-ASA.

N'imprime pas les fichiers de `essais/modele` : ils servent aux essais dans AéroLab. Les longerons sont des tubes en carbone.

## 2. Imprimer

- L'ASA demande un plateau à 90 ou 100 °C. Garde la rétraction et le
  ventilateur du profil ASA. Règle le débit avec un cube à une paroi, jusqu'à mesurer 0,45 mm.
- Hauteur de couche, parois, remplissages, supports et couture : ceux de la notice. Les pièces en ASA gardent leurs 2 parois.
- Imprimante fermée, refroidissement lent, pièce aérée : l'ASA dégage du styrène.
- Bordure de 8 mm sur les pièces citées dans la notice, et aussi sur les deux fuselages. Exception : `volets_ARD_x12` et `volets_ARG_x12` font
  248 mm de long sur un plateau de 256. Sépare-les en objets dans Bambu Studio et imprime 6 lamelles à la fois.
- Commence par `volets_AVD_x12`, puis un élevon et une trappe : ce sont les pièces qui tiennent le moins bien au plateau.
- L'ASA rétrécit en refroidissant. Avant de tout lancer, essaie un conduit haut avec son conduit bas, et les tubes de 10 et 6 mm dans l'aile.
- **Pèse `D7`** : environ 25 g attendus. S'il fait 20 g, ton LW-ASA mousse davantage : c'est très bien, l'étape 4 en tient compte.
  S'il dépasse 29 g, baisse le débit et recommence avant d'imprimer le reste : l'avion fini serait trop lourd.

## 3. Monter

- **Moteurs d'abord.** Une fois posées, les hélices sont enfermées dans les cassettes : vérifie les moteurs avant l'étape 2 de la notice.
  1. Câble l'électronique sur la table, avec les contrôles au voltmètre de `cablage.md`.
  2. Installe `elanion.uf2` (étape 4, points 1 et 2) et ouvre la console comme dans la notice.
  3. Tape `essai 0 8` (la première fois, la console affiche un avertissement : retape la commande), puis `essai 1 8`, jusqu'à `essai 4 8`. Ordre attendu : 0 avant droite, 1 arrière gauche, 2 avant gauche,
     3 arrière droite, 4 arrière. Vus de dessus, 0 et 1 tournent dans le sens anti-horaire, 2 et 3 dans le sens horaire.
  4. Numérote les trois fils de chaque moteur et leur pastille sur l'ESC. Il faut les dessouder pour les passer dans l'aile, puis les ressouder au
     même endroit : deux fils échangés, et le moteur tourne à l'envers.
- **Poussée**, tant qu'une cassette est libre (avant l'étape 6 de la notice) : voir la fin de l'étape 4.
- **GPS et boussole** : colle-les sous la trappe arrière, le bord avant du module à 9,5 cm du bord avant de la trappe. Ils sont alors à 6 cm des
  batteries et de l'ESC arrière. Torsade ensemble les fils + et − qui vont à cet ESC et plaque-les au plancher : ils passent juste dessous et
  peuvent fausser la boussole.
- **Batteries** : 151 mm entre le bout du nez (sans le tube de Pitot) et l'avant de la première. Tiens chacune avec une sangle velcro de 15 mm :
  elle descend dans une fente du plancher, passe dessous et remonte par l'autre. Cale-les devant et derrière avec de la mousse : les trappes ne
  tiennent que par des aimants.
- **Équilibre** : comme dans la notice, sur deux doigts sous le longeron principal, à 5 mm près. Vérifie aussi de gauche à droite.
- Ne rajoute pas de parois au bloc moteur sans déplacer la batterie : avec 3 parois il pèse 29 g de plus, tout à l'arrière. Il faut alors
  141 mm au lieu de 151.

## 4. Peser, puis installer le programme

**Pèse l'avion fini, avec ses deux batteries.** Le programme a besoin du bon poids : s'il se trompe de 10 %, le passage en mode avion rate dix
fois plus souvent en simulation.

- **Entre 2 200 et 2 450 g** : prends `3-logiciel/carte/elanion.uf2` tel quel.
- **Entre 1 950 et 2 200 g, ou 2 450 et 2 500 g** : refais-le avec ton poids, par exemple pour 2 100 g :
  ```
  sh compiler.sh 2100
  ```
  La commande se lance depuis le dossier `3-logiciel`. Elle refait des milliers de vols simulés à ce poids, puis crée le fichier.
- **En dehors** : ne vole pas, quelque chose ne va pas.

Ensuite, hélice arrière démontée et sans jamais armer :
1. Maintiens le bouton BOOTSEL du Pico 2 et branche l'USB. Un disque apparaît.
2. Glisse `elanion.uf2` dessus.
3. Fais les réglages de la notice, dans l'ordre. L'essai des moteurs est déjà fait à l'étape 3.

À savoir :
- S'il affiche « CAPTEURS », il refuse d'armer : le baromètre ou la centrale ne répond pas. En vol, le même message veut dire « pose-toi ».
- « ARMÉ SANS GPS » : il manque le GPS ou la boussole. Si la radio coupe, il se posera sur place au lieu de rentrer.
- Si la radio coupe puis revient, il s'arrête sur place. Pour repartir en avion, rebaisse puis relève l'interrupteur.

Si `compiler.sh` s'arrête avant d'afficher « Prêt », n'installe rien : `elanion.uf2` est encore l'ancien.

**Poussée des hélices.** La notice demande de la peser, puis de la noter dans `3-logiciel/noyau/src/reglages.rs`, à la ligne `poussee_vent`.
- La valeur est en **newtons** : 1,1 kg au peson s'écrit `10.8`, surtout pas `1.1`.
- Elle doit correspondre à une batterie à 15,6 V. Note la tension pendant l'essai et multiplie ta mesure deux fois par (15,6 ÷ tension). Exemple :
  1,2 kg à 16,4 V donnent 1,09 kg, donc `10.7`.
- La commande `essai` s'arrête à 15 % : pour la poussée maximale, il faut le testeur de servo sur l'ESC et une cassette solidement bridée, volets ouverts.
- Relance ensuite `sh compiler.sh` avec le poids de ton avion, par exemple `sh compiler.sh 2300`, et réinstalle le fichier.

## Les trois modes de pilotage

Interrupteur à 3 positions sur la voie 10 de la radio. Voie non réglée : assisté.

| Position | Mode | En avion | En drone |
|---|---|---|---|
| bas | Manuel | comme un FPV en acro : il garde l'angle que tu lui donnes, gaz directs | pareil : ni hauteur ni place tenues, gaz au milieu pour se porter à plat |
| milieu | Assisté | tu règles les gaz, il empêche d'aller trop lentement | tient sa place |
| haut | Économique | il règle les gaz seul, vers 45 km/h | comme assisté |

- Premiers vols en assisté. Essaie le manuel seulement après la voltige, à plus de 60 m de haut.
- Si la radio affiche « DECROCHAGE », ou si tu perds le contrôle : repasse en assisté, il se rattrape (25 m perdus au pire en simulation).
- En assisté et en économique, il refuse de descendre sous 8 m en avion. Pour te poser, repasse en drone.
- **En manuel, il ne reprend jamais la main près du sol : il peut s'écraser.** Il ne reste que le retour automatique (radio coupée ou batterie à
  bout) et la limite d'effort de l'aile. Si la radio coupe pendant un piqué trop bas, il n'aura pas la place de se redresser.
- Moteur arrière : ne reste pas plein gaz plus d'une dizaine de secondes, surtout en manuel. À fond il consomme environ 430 W pour 72 g, il
  chauffe vite. Touche-le après les premiers vols.
- La vitesse économique (12,4 m/s) est prudente : la soufflerie donne le minimum vers 11 m/s, le simulateur vers 12,4. Après une dizaine de vols,
  tu peux baisser `v_eco` de 0,3 en 0,3 en surveillant le courant affiché par la radio. Jamais sous 11,5 : à 10,5 il rallume les quatre hélices.
- Les réglages sont dans `3-logiciel/noyau/src/reglages.rs` (`v_eco`, `k_rafale`, `fpv_taux`, `acro_roulis`, `acro_tangage` pour la vivacité du manuel), à refaire si l'avion pèse un autre poids :
  `cargo run --release --example modes -- 12 12.4 13` compare plusieurs vitesses économiques.

## 5. Avant de voler

Suis les six étapes de la notice, dans l'ordre : poussée, avion attaché à 30 cm du sol, stationnaire, retour automatique, première transition, et
la voltige seulement après dix vols sans souci. Pour cette version, ajoute deux essais, batteries retirées :

- **Ailes** : retire les deux trappes, elles casseraient. Pose l'avion à l'envers, entre les deux dérives, sur une caisse de 20 cm de haut et de moins
  de 28 cm de large, couverte de mousse épaisse. Mets du sable en sachets fermés sur chaque aile, juste au-delà des volets, à environ 28 cm de
  l'axe de l'avion. Jamais sur les lamelles. Monte par paliers : 1,2 kg par aile, c'est le vol tout droit ; 4 kg, le maximum que le programme peut
  tirer en vol d'avion normal ; 5 kg, la voltige la plus dure. Si l'aile n'a pas tenu 4 kg, reste en stationnaire. Si elle n'a pas tenu 5 kg, pas
  de voltige.
- **Pieds** : laisse tomber l'avion de 5 cm, puis cherche des fissures, surtout autour des vis des moteurs.

Par vent en rafales, ne laisse pas l'avion seul au sol : une rafale de travers peut le retourner.

## Ce qui n'est pas prouvé

- Rien n'a été imprimé ni volé, et le programme n'a jamais tourné sur une vraie carte.
- Les 111 essais automatiques sont du calcul : 78 font voler un avion simulé, avec ou sans panne, et 33 vérifient des morceaux du programme. Ils
  supposent 11,5 N de poussée par hélice, à mesurer. Le dialogue avec les moteurs et les capteurs, lui, n'a été vérifié que par relecture.
- La masse et la résistance du LW-ASA sont des estimations, elles dépendent de ton impression.
- `essais-aerolab/` contient les essais du 28 décembre : soufflerie de 8 à 20° d'incidence pour chercher le décrochage, et banc d'essai des pièces
  les plus chargées. La soufflerie trouve 40 à 50 % de traînée en plus que le simulateur à basse vitesse : l'autonomie réelle sera plus courte.
- `essais/` contient la soufflerie et le calcul de solidité d'AéroLab. Les parois sont très fines pour ce calcul : prends ses chiffres comme des
  ordres de grandeur. Ses conseils « avance le centre de gravité » et « relève le bord de fuite » ont été essayés : ils font moins bien en vol simulé.

## Vidéo des composants et miniatures

- `page/composants.mp4` : visite de tous les composants, un par un (2 min 20).
- `miniature/petite blanche` : 14 cm, tout en blanc, un plateau, 1 h 16, 22 g de PLA.
- `miniature` : 24 cm, dessus blanc et ventre noir, deux plateaux, 2 h 44 + 3 h 33, 85 g de PLA.

Les fichiers `.gcode.3mf` sont déjà découpés pour la P2S (buse 0,4, plateau texturé, PLA générique). Les fichiers `-projet.3mf` se modifient.
Assemblage : goupilles entre les deux moitiés, puis dérives et hélice arrière. Une goutte de colle si c'est lâche, un coup de lime si ça force.

## Modifier l'avion

Les cotes sont dans `conception/forme.py`, ordre des scripts : `aero.py`, `assembler.py avion.pkl`, `masses.py avion.pkl`,
`vers_rust.py`, `exporter.py ../1-imprimer`. Il faut Python 3.11 et `manifold3d` 4 ; le Python de
macOS ne convient pas. Si un script affiche une erreur, arrête-toi : le suivant reprendrait les anciennes masses sans le dire. Termine toujours par
`compiler.sh`, et vérifie le poids qu'il affiche.

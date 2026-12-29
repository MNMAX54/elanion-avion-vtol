# ÉLANION

**Un avion imprimé en 3D qui décolle comme un drone et vole comme un avion.** Quatre hélices cachées dans l'aile le soulèvent, des volets se
referment, puis une cinquième hélice le pousse. Pièces, électronique et programme de vol : tout est ici.

![ÉLANION en vol](docs/img/demo.gif)

### [▶ Pilote-le dans ton navigateur](https://mnmax54.github.io/elanion-avion-vtol/ELANION.html)

Rien à installer. Le simulateur fait tourner le vrai programme de vol, celui prévu pour la carte. Clique sur *Prendre les commandes*, coupe la radio
ou tue un moteur, et regarde comment il s'en sort. Un ordinateur avec clavier est conseillé.

> **In English:** ÉLANION is a 3D-printed VTOL flying wing: four lift fans hidden in the wing behind shutters, one pusher propeller, and a
> custom flight controller written in Rust for the Raspberry Pi Pico 2. The [online simulator](https://mnmax54.github.io/elanion-avion-vtol/ELANION.html)
> runs the actual flight code compiled to WebAssembly. **It has only been simulated: nothing has been printed or flown yet.** Docs are in
> French. MIT license.

## Où en est le projet

⚠️ **Rien n'a encore été imprimé ni volé.** Le programme n'a jamais tourné sur une vraie carte. Tout ce qui suit vient du calcul et du simulateur.
C'est un prototype à construire avec prudence, pas un modèle éprouvé.

| | |
|---|---|
| Envergure | 1,24 m |
| Masse | 2 295 g avec les batteries (estimée) |
| Autonomie | 68 min en mode économique dans le simulateur, avec une réserve pour rentrer. À prévoir nettement moins en vrai |
| Vitesse économique | environ 45 km/h |
| Prix des pièces | environ 405 €, hors filament, radio et chargeur |
| Impression | 40 fichiers STL, plateau de 256 mm |
| Cerveau | Raspberry Pi Pico 2, programme en Rust |
| Essais automatiques | 111, tous réussis |

## Voir

| Une cassette | L'intérieur | Vue éclatée |
|---|---|---|
| ![Cassette](page/img/cassette.jpg) | ![Intérieur](page/img/interieur.jpg) | ![Éclaté](docs/img/eclate.jpg) |
| 12 lamelles, un conduit, un moteur | Batteries à l'avant, contrôleur au centre | 10 étapes de montage |

- [Film de présentation](page/film.mp4) (76 s). Il date de la première version : son prix et ses chiffres ont changé.
- [Visite des 20 composants](page/composants.mp4) (2 min 20)
- [Vidéo technique](docs/video/ELANION-technique.mp4) (86 s)

## Comment il vole

1. **Décoller** : les lamelles s'ouvrent, quatre hélices de 5 pouces portent l'avion.
2. **Basculer** : l'hélice arrière pousse, l'aile prend le relais en 5 s environ.
3. **Voler** : les quatre moteurs s'arrêtent, les volets se ferment. Le courant passe de 42 à 5 A dans le simulateur.
4. **Se poser** : à la verticale, pieds sortis.

Trois pilotages : *manuel*, *assisté* (celui par défaut) et *économique*. Si la radio coupe, il rentre et se pose seul : à moins de 8 m du départ dans
159 essais simulés sur 160.

## Par où commencer

| Tu veux... | Va voir |
|---|---|
| l'essayer | [le simulateur](https://mnmax54.github.io/elanion-avion-vtol/ELANION.html) |
| un petit modèle pour le bureau | [`miniature/petite blanche`](miniature/petite%20blanche) : 14 cm, 22 g de PLA, 1 h 16 |
| le construire | [docs/CONSTRUIRE.md](docs/CONSTRUIRE.md), puis la notice de la page |
| la liste d'achats et le câblage | [`2-electronique/`](2-electronique) |
| comprendre en détail | [document technique (PDF)](docs/ELANION-document-technique.pdf), écrit le 25 décembre 2026, avant les trois modes de pilotage |
| lire le programme de vol | [`3-logiciel/noyau/src/vol.rs`](3-logiciel/noyau/src/vol.rs) |

## Lancer les essais chez toi

Il faut [Rust](https://rustup.rs). Aucune carte n'est nécessaire.

```bash
git clone https://github.com/MNMAX54/elanion-avion-vtol.git
cd elanion-avion-vtol/3-logiciel
cargo test --release
```

78 essais font voler l'avion simulé, avec du vent et des pannes, et 33 vérifient des morceaux du programme. `sh compiler.sh` refait en plus le fichier de
la carte.

## Contenu

| Dossier | Contenu |
|---|---|
| `1-imprimer/` | les 40 STL, rangés par matière |
| `2-electronique/` | achats, câblage |
| `3-logiciel/noyau` | contrôleur de vol, sans dépendance au matériel |
| `3-logiciel/carte` | programme du Pico 2, et `elanion.uf2` prêt à installer |
| `3-logiciel/simulateur` | physique du vol, essais, version web |
| `conception/` | l'avion en Python : forme, CAO, masses, images |
| `essais/`, `essais-aerolab/` | soufflerie et résistance, calculées avec [AéroLab](https://github.com/MNMAX54/aerolab) |
| `miniature/`, `test-impression/` | petits modèles, pièces de réglage |
| `ELANION.html`, `page/` | la page interactive |

Tu utilises une IA pour lire ou modifier le projet ? Donne-lui [`AGENTS.md`](AGENTS.md).

## Sécurité

Un engin de 2,3 kg avec cinq hélices peut blesser. Avant tout vol, lis les contrôles de [docs/CONSTRUIRE.md](docs/CONSTRUIRE.md) et renseigne-toi sur
la réglementation des drones de ton pays. Tu construis et tu voles sous ta responsabilité.

## Licence

[MIT](LICENSE). `page/three.min.js` vient de [three.js](https://threejs.org), aussi sous licence MIT.

# ÉLANION : guide pour les agents IA

Avion à décollage vertical imprimé en 3D : aile volante de 1,24 m, 4 hélices de sustentation derrière des volets, 1 hélice arrière.
Code et docs en français. **État : simulé seulement. Jamais imprimé, jamais volé, programme jamais essayé sur une vraie carte.** Ne présente
aucun chiffre comme une mesure réelle.

## À lire selon la question

- Vue d'ensemble : `README.md`
- Construire, peser, régler, voler, limites connues : `docs/CONSTRUIRE.md`
- Câblage et broches du Pico 2 : `2-electronique/cablage.md`
- Le PDF de `docs/` date du 25 décembre 2026. En cas de désaccord, `docs/CONSTRUIRE.md` et le code font foi.

## Programme de vol (`3-logiciel/`)

- `noyau/` (`elanion-noyau`, sans accès au matériel) : `vol.rs` machine à états et lois de pilotage, `attitude.rs`, `position.rs`,
  `vertical.rs` estimation, `melangeur.rs` moteurs et volets, `reglages.rs` réglages, `geometrie.rs` constantes de l'avion.
- `simulateur/` : physique (`physique.rs`), missions, version web (`web.rs`). Il fait voler le même noyau que la carte.
- `carte/` : programme du RP2350. Hors de l'espace de travail Cargo, cible `thumbv8m.main-none-eabihf`.

## Vérifier

```bash
cd 3-logiciel
cargo test --release     # 111 essais, sans carte
sh compiler.sh           # essais, puis carte/elanion.uf2
```

## Pièges

- `geometrie.rs` contient la masse et les inerties. `sh compiler.sh 2100` les adapte au poids réel : une erreur de 10 % fait rater dix fois plus de
  passages en mode avion.
- `poussee_vent` (`reglages.rs`) est en newtons, pour une batterie à 15,6 V.
- Garde l'aile actuelle : centre de gravité avancé, réflexe, vrillage et bouts élargis ont tous été moins bons en vol simulé.
- La forme vient de `conception/forme.py`. Ordre des scripts : `aero.py`, `assembler.py avion.pkl`, `masses.py avion.pkl`, `vers_rust.py`,
  `exporter.py ../1-imprimer`, puis `compiler.sh`. Si l'un échoue, n'enchaîne pas.
- `page/vol.js` contient le simulateur compilé (WebAssembly) et `page/modele.js` le modèle 3D : fichiers générés, à ne pas éditer.
- Ne touche pas aux sécurités (armement, radio perdue, batterie critique) sans ajouter un essai dans `simulateur/tests/pannes.rs`.

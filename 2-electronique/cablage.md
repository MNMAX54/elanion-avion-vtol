# Câblage du contrôleur de vol

AV = avant, AR = arrière, D = droite, G = gauche. Toutes les masses (GND) reliées ensemble.

| Pico 2 | Va vers | Remarque |
|---|---|---|
| GP0 (TX) / GP1 (RX) | RX / TX du récepteur ELRS | croisés, récepteur en 5 V |
| GP2, GP3, GP4, GP5 | ESC 4-en-1 : moteurs AVD, ARG, AVG, ARD | DShot300 |
| GP6 | ESC 45 A de l'hélice arrière | DShot300 |
| GP7 | TX du capteur optique MTF-01P | capteur en 5 V, réglé sur « Micolink » avec MicoAssistant |
| GP8, GP9, GP10, GP11 | servos de volets AVD, ARG, AVG, ARD | servos en 5 V du BEC |
| GP12, GP13 | servos d'élevon droit, gauche | servos en 5 V du BEC |
| GP14, GP15, GP22 | servos de pieds nez, droite, gauche | servos en 5 V du BEC |
| GP16 / GP17 / GP18 / GP19 | ICM-42688-P : MISO / CS / SCK / MOSI | module en 3,3 V, X vers le nez, puce dessus |
| GP20 (SDA) / GP21 (SCL) | BMP280 (3,3 V), MS4525DO (5 V) et boussole du module GPS | les trois en parallèle |
| GP26 | milieu du pont 47 kΩ (batterie) / 10 kΩ (masse) | 100 nF entre GP26 et GND |
| GP27 / GP28 | TX / RX du GPS | croisés, GPS en 5 V, configuré tout seul par la carte |
| VSYS (broche 39) | 5 V du BEC à travers une diode 1N5817 | trait de la diode côté Pico |
| 3V3 (broche 36) | ICM-42688-P et BMP280 | |

## À savoir
- Batteries : deux packs identiques en parallèle avec un câble en Y. Ne les relie que s'ils ont la même tension à 0,1 V près, sinon l'un se vide violemment dans l'autre.
- Vérifie au voltmètre, avant de brancher le Pico : 5 V à la sortie du BEC et moins de 3,3 V sur GP26 batterie pleine (2,95 V attendu).
- Vérifie que SDA et SCL sont tirés vers 3,3 V et non 5 V, et que les sorties TX du GPS et du capteur optique sont en 3,3 V. Sinon, ajoute un convertisseur de niveau.
- GPS et boussole à plus de 6 cm des gros fils, des ESC et des batteries : le courant fausse la boussole. Sous la trappe arrière, c'est le bord avant du module à 9,5 cm du bord avant de la trappe. Torsade ensemble les fils + et − de l'ESC arrière et plaque-les au plancher.
- Moteurs : vérifie leur ordre et leur sens sur la table, sans hélice, avant de fermer les cassettes. Numérote les trois fils de chacun avant de les dessouder pour les passer dans l'aile : deux fils échangés, et il tourne à l'envers.
- Condensateur 1000 µF 35 V soudé au plus près de l'arrivée batterie de l'ESC 4-en-1.
- Pitot : protège-le du vent à l'allumage (il fait son zéro pendant 2 s). Si la vitesse reste à 0 quand tu souffles dedans, inverse ses deux tuyaux.
- Mousse double face de 3 mm sous la plaque : elle filtre les vibrations.
- Pas de buzzer : si l'avion se pose loin, ses moteurs sifflent tout seuls pour t'aider à le retrouver, et la radio annonce les alertes.

#!/bin/sh
# Reteste le contrôleur de vol et crée le fichier de la carte. Il faut Rust : https://rustup.rs
#   sh compiler.sh          avec la masse calculée (conception/masses.py)
#   sh compiler.sh 2150     avec le poids réel de l'avion fini, en grammes, batteries comprises
set -e
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
command -v cargo >/dev/null || { echo "Rust n'est pas installé : va sur https://rustup.rs"; exit 1; }
export CARGO_TARGET_DIR="$HOME/Library/Caches/elanion-rust"
if [ -n "$1" ]; then python3 - "$1" <<'PY'
import re, sys
try: g = float(sys.argv[1].replace(',', '.'))
except ValueError: sys.exit('Poids illisible : écris un nombre de grammes, par exemple sh compiler.sh 2150')
if not 1950 <= g <= 2500: sys.exit("Poids refusé : %g g. Les essais simulés couvrent 1950 à 2500 g, batteries comprises." % g)
f = 'noyau/src/geometrie.rs'; s = open(f, encoding='utf8').read(); k = g/1000/float(re.search(r'const MASSE: f32 = ([\d.]+);', s)[1])
for c in ('MASSE', 'I_ROULIS', 'I_TANGAGE', 'I_LACET'):                 # les inerties suivent la masse
    s, n = re.subn(r'(const %s: f32 = )([\d.]+);' % c, lambda m: '%s%r;' % (m[1], float('%.6g' % (float(m[2])*k))), s); assert n == 1, c
open(f, 'w', encoding='utf8').write(s); print("== masse réglée à %g g" % g)
PY
fi
for c in thumbv8m.main-none-eabihf wasm32-unknown-unknown; do rustup target list --installed | grep -q $c || rustup target add $c; done
if [ -z "$1" ]; then echo "== essais en vol simulés"; cargo test --release
else echo "== essais en vol simulés à ce poids"; cargo test --release -p elanion-noyau; cargo run --release --example robustesse -- 1600 960 verifie; fi
echo "== programme de la carte"; (cd carte && cargo build --release)
python3 carte/elf2uf2.py "$CARGO_TARGET_DIR/thumbv8m.main-none-eabihf/release/elanion" carte/elanion.uf2
echo "Prêt : 3-logiciel/carte/elanion.uf2 pour un avion de $(sed -n 's/^pub const MASSE: f32 = \(.*\);/\1/p' noyau/src/geometrie.rs) kg"

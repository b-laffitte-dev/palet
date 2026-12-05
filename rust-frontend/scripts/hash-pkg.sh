#!/bin/bash

# Hash les artefacts wasm-bindgen de rust-frontend/pkg et réécrit les
# références dans index.html, pour servir /pkg/ en "immutable" :
# chaque build produit des noms de fichiers content-hashés (URLs uniques),
# donc plus aucun cache navigateur/proxy ne peut mélanger deux générations
# de glue JS et de wasm (sinon : "wasm.__wasm_bindgen_func_elem_XXXX is not
# a function" au démarrage).
#
# Usage : hash-pkg.sh <pkg_dir> <index.html>
#   1. renomme palet_frontend_bg.wasm -> palet_frontend_bg-<hash>.wasm
#   2. réécrit la référence du .wasm dans palet_frontend.js
#   3. renomme palet_frontend.js      -> palet_frontend-<hash>.js
#      (hash calculé APRÈS l'étape 2, pour couvrir le contenu final)
#   4. réécrit /pkg/palet_frontend.js dans index.html
#
# Le hash est lu dans le contenu (sha256, 16 premiers caractères hex) :
# deux builds identiques produisent les mêmes noms, un contenu différent
# produit un nom différent.

set -euo pipefail

pkg_dir=$1
index_html=$2

wasm="$pkg_dir/palet_frontend_bg.wasm"
js="$pkg_dir/palet_frontend.js"

if [ ! -f "$wasm" ] || [ ! -f "$js" ]; then
    echo "ERREUR: $wasm ou $js est absent (wasm-bindgen non exécuté ?)" >&2
    exit 1
fi

hash_of() {
    sha256sum "$1" | cut -d' ' -f1 | cut -c1-16
}

# sed via fichier temporaire (portable GNU/BSD : "sed -i" sans argument
# n'existe pas sur macOS).
replace_in() {
    sed "s|$2|$3|g" "$1" > "$1.tmp" && mv "$1.tmp" "$1"
}

wasm_hash=$(hash_of "$wasm")
mv "$wasm" "$pkg_dir/palet_frontend_bg-${wasm_hash}.wasm"
replace_in "$js" 'palet_frontend_bg\.wasm' "palet_frontend_bg-${wasm_hash}.wasm"

js_hash=$(hash_of "$js")
mv "$js" "$pkg_dir/palet_frontend-${js_hash}.js"
replace_in "$index_html" '/pkg/palet_frontend\.js' "/pkg/palet_frontend-${js_hash}.js"

echo "pkg hashé : palet_frontend-${js_hash}.js / palet_frontend_bg-${wasm_hash}.wasm"

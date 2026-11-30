#!/bin/sh
set -e
mkdir -p "$(dirname "$0")/../assets/fonts"
cd "$(dirname "$0")/../assets/fonts"
CSS=$(curl -s -A "Mozilla/5.0" "https://fonts.googleapis.com/css2?family=Oswald:wght@700&family=Archivo+Narrow:wght@700&family=Courier+Prime:wght@700&display=swap")
echo "$CSS"
# Known gstatic URLs may rotate; parse by order: Archivo, Courier, Oswald in css2 output varies.
# Fallback direct URLs captured 2026-11-30:
curl -sL -o Oswald-Bold.ttf "https://fonts.gstatic.com/s/oswald/v57/TK3_WkUHHAIjg75cFRf3bXL8LICs1xZogUE.ttf"
curl -sL -o ArchivoNarrow-Bold.ttf "https://fonts.gstatic.com/s/archivonarrow/v35/tss5ApVBdCYD5Q7hcxTE1ArZ0Zz8oY2KRmwvKhhvy1aKpA.ttf"
curl -sL -o Mono.ttf "https://fonts.gstatic.com/s/courierprime/v11/u-4k0q2lgwslOqpF_6gQ8kELY7pMf-c.ttf"
ls -lh

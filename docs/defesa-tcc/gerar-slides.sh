#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if command -v pandoc >/dev/null 2>&1; then
  pandoc_bin="$(command -v pandoc)"
elif [[ -x ../aula-tcc/.tools/bin/pandoc ]]; then
  pandoc_bin=../aula-tcc/.tools/bin/pandoc
else
  echo 'Instale Pandoc no PATH ou use as ferramentas locais da aula.' >&2
  exit 1
fi
if command -v tectonic >/dev/null 2>&1; then
  tectonic_bin="$(command -v tectonic)"
elif [[ -x ../aula-tcc/.tools/bin/tectonic ]]; then
  tectonic_bin=../aula-tcc/.tools/bin/tectonic
else
  echo 'Instale Tectonic no PATH ou use as ferramentas locais da aula.' >&2
  exit 1
fi
"$pandoc_bin" slides.md --from markdown-auto_identifiers --to beamer --standalone \
  --syntax-definition template/gleam.xml \
  --metadata-file template/metadata.yml --metadata-file metadata-defesa.yml \
  --template template/default.beamer -V mathspec -o slides.tex
"$tectonic_bin" --keep-logs slides.tex
echo "PDF atualizado: $PWD/slides.pdf"

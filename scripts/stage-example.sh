#!/usr/bin/env bash
set -euo pipefail
usage() { echo "Usage: bash scripts/stage-example.sh [--example raw-scatter|explanatory-figures|paired-figures] [--mdbook PATH] [--editions html|both] [--output NEW_DIRECTORY]" >&2; }
example=raw-scatter
editions=html
host=mdbook
output=
while (($#)); do
  case "$1" in
    --example) (($# >= 2)) || { usage; exit 2; }; example=$2; shift 2 ;;
    --editions) (($# >= 2)) || { usage; exit 2; }; editions=$2; shift 2 ;;
    --mdbook) (($# >= 2)) || { usage; exit 2; }; host=$2; shift 2 ;;
    --output) (($# >= 2)) || { usage; exit 2; }; output=$2; shift 2 ;;
    *) usage; exit 2 ;;
  esac
done
case "$example" in
  raw-scatter|explanatory-figures|paired-figures) ;;
  *) usage; exit 2 ;;
esac
case "$editions" in
  html|both) ;;
  *) usage; exit 2 ;;
esac
if [[ "$example" == paired-figures ]]; then
  command -v mdbook-mathscribe >/dev/null || { echo "paired-figures requires mdbook-mathscribe on PATH" >&2; exit 1; }
  if [[ "$editions" == both ]]; then
    mdbook-mathscribe supports epub >/dev/null 2>&1 || { echo "paired EPUB requires an EPUB-capable mdbook-mathscribe" >&2; exit 1; }
  else
    mdbook-mathscribe supports html >/dev/null 2>&1 || { echo "paired HTML requires an HTML-capable mdbook-mathscribe" >&2; exit 1; }
  fi
fi
repo=$(cd "$(dirname "$0")/.." && pwd)
if [[ -z "$output" ]]; then
  output=$(mktemp -d "${TMPDIR:-/tmp}/plotters-study.XXXXXX")
else
  [[ ! -e "$output" ]] || { echo "Output must be a new directory" >&2; exit 1; }
  mkdir -p "$output"
fi
output=$(cd "$output" && pwd)
cp -R "$repo/examples/$example/." "$output/"
# The example may be read-only. Grant owner write access only to the
# newly staged directories where configuration and generated files go.
find "$output" \( -type d -o -type f \) -exec chmod u+w {} +
sed 's/allow-source-writes = false/allow-source-writes = true/' "$output/book.toml" > "$output/book.toml.tmp"
mv "$output/book.toml.tmp" "$output/book.toml"
if [[ "$editions" == both ]]; then
  sed 's/renderers = \["html"\]/renderers = ["html", "epub"]/' "$output/book.toml" > "$output/book.toml.tmp"
  mv "$output/book.toml.tmp" "$output/book.toml"
  cp "$repo/docs/epub.css" "$output/plotters-epub.css"
  printf '\n[output.epub]\nepub-version = 3\nadditional-css = ["plotters-epub.css"]\n' >> "$output/book.toml"
fi
echo "Staged book: $output"
"$host" build "$output"
if [[ "$editions" == both ]]; then
  case "$example" in
    raw-scatter) title="Scatter studies" ;;
    explanatory-figures) title="Scientific figures" ;;
    paired-figures) title="Paired figures" ;;
  esac
  raw="$output/book/epub/$title.epub"
  publication="$output/book/$title publication.epub"
  mdbook-plotters finalize-epub "$raw" "$publication"
  echo "HTML: $output/book/html/index.html"
  echo "Raw EPUB: $raw"
  echo "Publication EPUB: $publication"
else
  echo "HTML: $output/book/index.html"
fi

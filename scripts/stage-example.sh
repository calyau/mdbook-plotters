#!/usr/bin/env bash
set -euo pipefail
usage() { echo "Usage: bash scripts/stage-example.sh [--example raw-scatter|explanatory-figures] [--mdbook PATH] [--output NEW_DIRECTORY]" >&2; }
example=raw-scatter
host=mdbook
output=
while (($#)); do
  case "$1" in
    --example) (($# >= 2)) || { usage; exit 2; }; example=$2; shift 2 ;;
    --mdbook) (($# >= 2)) || { usage; exit 2; }; host=$2; shift 2 ;;
    --output) (($# >= 2)) || { usage; exit 2; }; output=$2; shift 2 ;;
    *) usage; exit 2 ;;
  esac
done
case "$example" in
  raw-scatter|explanatory-figures) ;;
  *) usage; exit 2 ;;
esac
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
chmod u+w "$output" "$output/src" "$output/src/study"
sed 's/allow-source-writes = false/allow-source-writes = true/' "$output/book.toml" > "$output/book.toml.tmp"
mv "$output/book.toml.tmp" "$output/book.toml"
echo "Staged book: $output"
"$host" build "$output"
echo "HTML: $output/book/index.html"

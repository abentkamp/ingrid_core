#!/usr/bin/env bash
# Build puzzles/NNN/puzzle-NNN.pdf for every puzzle in puzzles/index.json, then sammlung.pdf and
# sammlung-ohne-loesung.pdf (puzzles only, no solution pages).
# Puzzles without clues.json get placeholder clues (for layout review only).
set -euo pipefail
cd "$(dirname "$0")/.."

TYPST=${TYPST:-.tools/typst}
[ -x "$TYPST" ] || scripts/setup.sh

with_clues=()
for dir in puzzles/[0-9]*; do
  nr=$(basename "$dir")
  [ -f "$dir/puzzle.json" ] || continue
  args=(--root . --input "nr=$nr")
  if [ -f "$dir/clues.json" ]; then
    args+=(--input clues=1)
    with_clues+=("$nr")
  fi
  "$TYPST" compile "${args[@]}" typst/einzeln.typ "$dir/puzzle-$nr.pdf"
  echo "$dir/puzzle-$nr.pdf"
  "$TYPST" compile "${args[@]}" --input solution=0 typst/einzeln.typ "$dir/puzzle-$nr-ohne-loesung.pdf"
  echo "$dir/puzzle-$nr-ohne-loesung.pdf"
done

# English puzzles (puzzles-en/): single PDFs only.
for dir in puzzles-en/[0-9]*; do
  [ -f "$dir/puzzle.json" ] || continue
  nr=$(basename "$dir")
  args=(--root . --input "nr=$nr" --input dir=puzzles-en)
  [ -f "$dir/clues.json" ] && args+=(--input clues=1)
  "$TYPST" compile "${args[@]}" typst/einzeln.typ "$dir/puzzle-$nr.pdf"
  echo "$dir/puzzle-$nr.pdf"
  "$TYPST" compile "${args[@]}" --input solution=0 typst/einzeln.typ "$dir/puzzle-$nr-without-solution.pdf"
  echo "$dir/puzzle-$nr-without-solution.pdf"
done

# Hexagonal puzzles (puzzles-hex/): single PDFs only, own template.
for dir in puzzles-hex/[0-9]*; do
  [ -f "$dir/puzzle.json" ] || continue
  nr=$(basename "$dir")
  args=(--root . --input "nr=$nr")
  [ -f "$dir/clues.json" ] && args+=(--input clues=1)
  "$TYPST" compile "${args[@]}" typst/hex.typ "$dir/puzzle-$nr.pdf"
  echo "$dir/puzzle-$nr.pdf"
  "$TYPST" compile "${args[@]}" --input solution=0 typst/hex.typ "$dir/puzzle-$nr-ohne-loesung.pdf"
  echo "$dir/puzzle-$nr-ohne-loesung.pdf"
done

clues_csv=$(IFS=,; echo "${with_clues[*]:-}")
"$TYPST" compile --root . --input "clues=$clues_csv" typst/sammlung.typ sammlung.pdf
echo sammlung.pdf
"$TYPST" compile --root . --input "clues=$clues_csv" --input solutions=0 typst/sammlung.typ sammlung-ohne-loesung.pdf
echo sammlung-ohne-loesung.pdf

#!/bin/sh
# Regenerates rust/app/src/java/number_oracle.tsv from Java 21.
# Run from anywhere; needs javac and java on PATH.
set -e
here=$(cd "$(dirname "$0")" && pwd)
out="$here/../../app/src/java/number_oracle.tsv"
tmp=$(mktemp -d)
javac -nowarn -encoding UTF-8 -d "$tmp" "$here/NumberOracle.java"
java -Duser.language=en -Duser.country=US -cp "$tmp" NumberOracle > "$out"
rm -rf "$tmp"
echo "wrote $out ($(wc -l < "$out") lines)"

#!/bin/bash
# Compile the Rattle port, with no proofs.
#
#   rattle/tools/build.sh RATTLE [OUTPUT]
#
# RATTLE is the `rattle/` folder of a checkout of github.com/anthropics/rattle.
# This uses its finished compiler (build/rattle) if there is one, or else the
# one from stage 1 or 2 of its bootstrap, which is enough and is ready hours
# earlier. COMPILER=.. names another. OUTPUT is a folder, by default
# rattle/build, which gets the executables `app` and `oracle`. The standard
# library is compiled into OUTPUT/library once per compiler.

set -euo pipefail

here=$(cd "$(dirname "$0")/.." && pwd)
rattle=$(realpath "${1:?usage: build.sh RATTLE [OUTPUT]}")
output=${2:-$here/build}
if [ -z "${COMPILER:-}" ]; then
  for stage in build/rattle build/stage2/rattle build/stage1/bootstrap; do
    [ -x "$rattle/$stage" ] && COMPILER=$rattle/$stage && break
  done
fi
: "${COMPILER:?no compiler in $rattle/build: run its bootstrap.sh first}"
echo "compiler: $COMPILER"

library=$output/library
mkdir -p "$library"
output=$(realpath "$output") library=$output/library

# Another compiler's files are of no use.
stamp=$(sha256sum "$COMPILER" | cut -d' ' -f1)
if [ "$(cat "$library/compiler" 2> /dev/null)" != "$stamp" ]; then
  rm -f "$library"/*.{interface,codegen-interface,object}
  echo "$stamp" > "$library/compiler"
fi

# compile FOLDER CRATE ROOT DEPENDENCY..: three steps, which run at once. Each
# writes to a temporary name first, so that a failed one leaves nothing behind.
compile() {
  local folder=$1 crate=$2 root=$3 step dependency found options=() jobs=() status=0
  for dependency in "${@:4}"; do
    [ -e "$output/$dependency.interface" ] && found=$output/$dependency || found=$library/$dependency
    options+=(--interface "$found.interface" --codegen-interface "$found.codegen-interface")
  done
  for step in interface codegen-interface object; do
    {
      "$COMPILER" "$step" --library-crates core,os,access,heap,global,alloc,std --crate-name "$crate" \
        --output "$folder/$crate.$step.new" $([ $step != object ] || echo --baseline) "${options[@]}" "$root" &&
        mv "$folder/$crate.$step.new" "$folder/$crate.$step"
    } &
    jobs+=($!)
  done
  for step in "${jobs[@]}"; do wait "$step" || status=1; done
  return $status
}

while read -r crate dependencies; do
  [ -e "$library/$crate.object" ] && [ -e "$library/$crate.interface" ] &&
    [ -e "$library/$crate.codegen-interface" ] && continue
  echo "library: $crate"
  # shellcheck disable=SC2086
  compile "$library" "$crate" "$rattle/library/$crate/src/lib.rt" $dependencies
done << 'END'
core
os core
access core os
heap core access os
global core
alloc core global
std core os access heap global alloc
END

rm -f "$output"/{ums,app,oracle}{,.interface,.codegen-interface,.object}
echo "ums"
compile "$output" ums "$here/ums/src/lib.rt" core std
for program in app oracle; do
  echo "$program"
  compile "$output" $program "$here/$program/src/main.rt" core std ums
  "$COMPILER" link --library-crates core,os,access,heap,global,alloc,std --crate-name $program --unproved \
    --output "$output/$program" "$library"/*.object "$output/ums.object" "$output/$program.object"
  chmod +x "$output/$program"
done
ls -l "$output/app" "$output/oracle"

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
stamp="$(sha256sum "$COMPILER" | cut -d' ' -f1) optimized"
if [ "$(cat "$library/compiler" 2> /dev/null)" != "$stamp" ]; then
  rm -f "$library"/*.{interface,codegen-interface,bodies,rtg,object}
  echo "$stamp" > "$library/compiler"
fi

# run STEP FOLDER CRATE ARGUMENT..: writes FOLDER/CRATE.STEP. It writes to a
# temporary name first, so that a failed step leaves nothing behind.
run() {
  local step=$1 made=$2/$3
  "$COMPILER" "$step" --library-crates core,os,access,heap,global,alloc,std --crate-name "$3" \
    --output "$made.$step.new" "${@:4}" && mv "$made.$step.new" "$made.$step"
}

# compile FOLDER CRATE ROOT DEPENDENCY..: three steps, which run at once, and then
# the machine code. With `object --baseline` in place of the last two, the program
# would be 20 times slower.
compile() {
  local folder=$1 crate=$2 root=$3 dependency found options=() jobs=() job status=0
  for dependency in "${@:4}"; do
    [ -e "$output/$dependency.interface" ] && found=$output/$dependency || found=$library/$dependency
    options+=(--interface "$found.interface" --codegen-interface "$found.codegen-interface")
  done
  run interface "$folder" "$crate" "${options[@]}" "$root" & jobs+=($!)
  run codegen-interface "$folder" "$crate" "${options[@]}" "$root" & jobs+=($!)
  run bodies "$folder" "$crate" --export-output "$folder/$crate.rtg" "${options[@]}" "$root" & jobs+=($!)
  for job in "${jobs[@]}"; do wait "$job" || status=1; done
  [ $status = 0 ] || return 1
  run object "$folder" "$crate" --threads 4 "$folder/$crate.bodies" "${exports[@]}"
}
# What the crates so far export. The machine code of each later one needs all of it.
exports=()

while read -r crate dependencies; do
  # This is made last.
  if [ ! -e "$library/$crate.object" ]; then
    echo "library: $crate"
    # shellcheck disable=SC2086
    compile "$library" "$crate" "$rattle/library/$crate/src/lib.rt" $dependencies
  fi
  exports+=("$library/$crate.rtg")
done << 'END'
core
os core
access core os
heap core access os
global core
alloc core global
std core os access heap global alloc
END

rm -f "$output"/{ums,app,oracle}{,.interface,.codegen-interface,.bodies,.rtg,.object}
echo "ums"
compile "$output" ums "$here/ums/src/lib.rt" core std
exports+=("$output/ums.rtg")
for program in app oracle; do
  echo "$program"
  compile "$output" $program "$here/$program/src/main.rt" core std ums
  "$COMPILER" link --library-crates core,os,access,heap,global,alloc,std --crate-name $program --unproved \
    --output "$output/$program" "$library"/*.object "$output/ums.object" "$output/$program.object"
  chmod +x "$output/$program"
done
ls -l "$output/app" "$output/oracle"

#!/bin/bash
# Prove that the Rattle port has no undefined behavior, and build it with that proof.
#
#   rattle/tools/prove.sh RATTLE                   the whole proof; writes rattle/build/app-proved
#   rattle/tools/prove.sh RATTLE trial [OPTION..]  shows what the port leaves open; no verdict
#
# RATTLE is the `rattle/` folder of a checkout of github.com/anthropics/rattle. This
# needs its finished compiler (build/rattle) or the one from stage 2 of its bootstrap,
# since the one from stage 1 has no prover. COMPILER=.. names another. A trial takes
# about a minute once the library is ready, and `--only java-date-` narrows it to the
# functions whose names start so, with `-` for `::`.
#
# Everything is written below rattle/build/proof. The library's steps are done once for
# each compiler, logic and library. THREADS is 4 by default, and more take more memory.
# A whole proof also writes rattle/PROVED, to be committed: which Rattle proved which
# sources. tools/proof_stamp.py compares it with the sources.
#
# These are the steps and options of Rattle's own Bazel rules (bazel/{rules,proofs,dev,
# logic}.bzl and library/*/BUILD.bazel), run by hand. Rattle's docs/THREAT_MODEL.md says
# what a verdict rests on, and warns of stale caches in such runs. So each step whose
# output counts starts with no cache.

set -euo pipefail
shopt -s inherit_errexit
export LC_ALL=C

port=$(cd "$(dirname "$0")/.." && pwd)
rattle_root=$(realpath "${1:?usage: prove.sh RATTLE [trial [OPTION..]]}")
mode=${2:-verdict}
state=$port/build/proof
threads=${THREADS:-4}
die() { echo "prove.sh: $*" >&2; exit 1; }
[ "$mode" = verdict ] || [ "$mode" = trial ] || die "the second word is \`trial\` or nothing, not $mode"

if [ -z "${COMPILER:-}" ]; then
  for stage in build/rattle build/stage2/rattle; do
    [ -x "$rattle_root/$stage" ] && COMPILER=$rattle_root/$stage && break
  done
fi
: "${COMPILER:?no compiler with a prover in $rattle_root/build: run its bootstrap.sh to the end of stage 2}"
[ -f "$COMPILER" ] && [ -x "$COMPILER" ] || die "there is no compiler at $COMPILER"
compiler=$(realpath "$COMPILER")
echo "compiler: $compiler"

# Every step has to name a root file in the same way, so all run from here.
cd "$rattle_root"
[ -d build/call-table/src ] || die "build/call-table is missing; Rattle's bootstrap writes it"

mkdir -p "$state"
exec 9> "$port/build/proof.lock"
flock -n 9 || die "another prove.sh is running"
rattle() { "$compiler" "$@" 9>&-; }

# ---- The logic: each library's folder and name, after those that it imports

logic_libraries='antt/lib std
antt/lib/native native
antt/port/collections collections
antt/port/seplogic seplogic
logic/semantics/integers RattleIntegers
logic/semantics/trees RattleTrees
logic/semantics/ieee RattleIeee
logic/semantics/language RattleLanguage
logic/guarantees/typecheck RattleTypeCheck
logic/semantics/memory RattleMemory
logic/semantics/denotation RattleDenotation
logic/semantics/machine RattleMachine
logic/guarantees RattleGuarantees
logic/linux/inputs RattleLinuxInputs
logic/assembly RattleAssembly
logic/routines RattleRoutines
build/call-table RattleCallTable
logic/linux/calls RattleLinux
logic/assertions RattleAssertions
logic/triples RattleTriples
logic/ownership RattleOwnership
logic/specs RattleSpecs
logic/linux/signatures RattleLinuxSignatures
logic/descriptions RattleDescriptions
logic/generated RattleGenerated
logic/sep RattleSep
logic/types RattleTypes
logic/contracts RattleContracts
logic/statements RattleStatements
logic/coroutines RattleCoroutines
logic/typing RattleTyping
logic/futures RattleFutures
logic/glue RattleGlue
antt/lib/reals reals
logic/floats RattleFloats
logic/foreign RattleForeign
logic/swapping RattleSwapping
antt/lib/native-text text
logic/checker RattleChecker
logic/linux/descriptors RattleLinuxDescriptors
logic/reordering RattleReordering'
# Only the verdict has this one.
linux_library='logic/linux/host RattleLinuxHost'

hash_libraries() {
  local folder library files
  while read -r folder library; do
    files=$(find -L "$folder/src" -name '*.antt' -printf '%P\n' | sort)
    # shellcheck disable=SC2086
    bash bazel/hash_library.sh "$library" "$folder/src" $files
  done <<< "$1"
}

logic_words=()
while read -r folder library; do logic_words+=(--logic "$library=$folder/src"); done <<< "$logic_libraries"
read -r folder library <<< "$linux_library"
linux_words=("${logic_words[@]}" --logic "$library=$folder/src")

# ---- Finished steps, which hold for one compiler, logic and library

# once NAME COMMAND..
once() {
  [ ! -e "$state/done/$1" ] || return 0
  echo "$(date +%T) $1"
  "${@:2}"
  touch "$state/done/$1"
}

check_state() {
  local new
  new=$(sha256sum < "$compiler"
    hash_libraries "$logic_libraries"
    hash_libraries "$linux_library"
    find -L library -type f \( -name '*.rt' -o -name '*.antt' \) -print0 | sort -z | xargs -0 sha256sum | sha256sum)
  if [ "$(cat "$state/stamp" 2> /dev/null)" != "$new" ]; then
    rm -rf "${state:?}"
    mkdir -p "$state/done"
    hash_libraries "$logic_libraries" > "$state/logic.hashes"
    echo "$new" > "$state/stamp"
  fi
}

# AnTT trusts the cache beside a step's output.
fresh_cache() { rm -rf "${state:?}/${1:?}.cache"; }

check_logic() {
  rm -rf "${state:?}/checked_logic"
  rattle logic --crate-name checked_logic --output "$state/checked_logic" --threads "$threads" \
    --logic-hashes "$state/logic.hashes" "${logic_words[@]}"
}

check_linux_logic() {
  { cat "$state/logic.hashes"; hash_libraries "$linux_library"; } > "$state/linux.hashes"
  rm -rf "${state:?}/checked_linux_logic"
  cp -RL "$state/checked_logic" "$state/checked_linux_logic"
  chmod -R u+w "$state/checked_linux_logic"
  rattle logic --crate-name checked_linux_logic --output "$state/checked_linux_logic" --threads "$threads" \
    --logic-hashes "$state/linux.hashes" "${linux_words[@]}"
}

# prove STEP OUTPUT ARGUMENT..: a step that reads the logic
prove() {
  rattle "$1" --output "$state/$2" --threads "$threads" --logic-hashes "$state/logic.hashes" \
    --checked-logic "$state/checked_logic" "${logic_words[@]}" --untracked "${@:3}"
}

# ---- The library, as library/*/BUILD.bazel has it

library=(core os access heap global alloc std)
declare -A direct=(
  [core]='' [os]=core [access]='core os' [heap]='core access os' [global]=core [alloc]='core global'
  [std]='core access alloc global heap os'
)
declare -A depth=([core]=2 [os]=1 [access]=0 [heap]=4 [global]='' [alloc]=6 [std]=9)
# A verdict fails if the program reaches one of these.
declare -A unproved=(
  [core]='any-outline-unproved mem-unproved object-unproved slice-disjoint-unproved'
  [alloc]='alloc-unproved object-unproved vec-unproved'
  [std]='error-unproved object-unproved rc-object-counts-unproved string-unproved sync-arc-object-counts-unproved'
)
runs_constants() { case $1 in heap | alloc | std) ;; *) return 1 ;; esac; }

# These add to `words` the files of the crates that they are given.
words=()
interfaces() { local it; for it; do words+=(--interface "$state/$it.interface"); done; }
layouts() { local it; for it; do words+=(--codegen-interface "$state/$it.rtc"); done; }
contracts_of() { local it; for it; do words+=(--contracts "$state/$it.contracts"); done; }
records_of() { local it; for it; do words+=(--records "$state/$it.contracts.records"); done; }

# antt_files FOLDER PREFIX: each .antt file under it, by its path from there
antt_files() {
  local file
  [ -d "$1" ] || return 0
  while read -r file; do words+=(--antt "$2$file=$1/$file"); done < <(find -L "$1" -name '*.antt' -printf '%P\n' | sort)
}

# write_interface CRATE ROOT DEPENDENCY..
write_interface() {
  words=()
  [ ! "${direct[$1]+is_library}" ] || words+=(--library-crates "$1")
  interfaces "${@:3}"
  layouts "${@:3}"
  rattle interface --crate-name "$1" --threads "$threads" --output "$state/$1.interface" \
    "${words[@]}" --codegen-output "$state/$1.rtc" "$2"
}

# library_words CRATE: what its two proving steps share
library_words() {
  [ ! "${depth[$1]}" ] || words+=(--max-type-depth "${depth[$1]}")
  # shellcheck disable=SC2086
  interfaces ${direct[$1]}
  # shellcheck disable=SC2086
  ! runs_constants "$1" || layouts ${direct[$1]}
  # shellcheck disable=SC2086
  contracts_of ${direct[$1]}
}

library_contracts() {
  local folder=library/$1 names
  # shellcheck disable=SC2086
  names=$(echo ${direct[$1]} "$1" | tr ' ' ,)
  words=(--crate-name "$1" --library-crates "$names")
  library_words "$1"
  antt_files "$folder/specs" ''
  [ ! -e "$folder/proofs/Impls.antt" ] || words+=(--antt "../proofs/Impls.antt=$folder/proofs/Impls.antt")
  antt_files "$folder/proofs/Impls" ../proofs/Impls/
  fresh_cache "$1.contracts"
  prove contracts "$1.contracts" "${words[@]}" "$folder/src/lib.rt"
}

library_theorem() {
  local folder=library/$1 module
  words=(--crate-name "$1" --library-crates "$1" --sliced)
  for module in ${unproved[$1]:-}; do words+=(--unproved-module "$module"); done
  library_words "$1"
  contracts_of "$1"
  antt_files "$folder/proofs" ''
  fresh_cache "$1.theorem"
  prove theorem "$1.theorem" "${words[@]}" "$folder/src/lib.rt"
}

prepare() {
  local crate
  check_state
  once logic check_logic
  for crate in "${library[@]}"; do
    # shellcheck disable=SC2086
    once "$crate.interface" write_interface "$crate" "library/$crate/src/lib.rt" ${direct[$crate]}
    once "$crate.contracts" library_contracts "$crate"
  done
}

# ---- The port. It changes, so its steps run each time.

ums_root=$port/ums/src/lib.rt app_root=$port/app/src/main.rt

# It has thread locals, so it needs the layouts too.
ums_words() {
  words=(--crate-name ums)
  interfaces core std
  layouts core std
  contracts_of "${library[@]}"
}

app_words() {
  words=(--crate-name app)
  interfaces core std ums
  contracts_of "${library[@]}" ums
}

ums_contracts() {
  echo "$(date +%T) ums.interface, ums.contracts"
  write_interface ums "$ums_root" core std
  ums_words
  # Unlike a theorem's, this step's options name the library's crates.
  words+=(--library-crates "$(echo "${library[@]}" | tr ' ' ,)")
  fresh_cache ums.contracts
  prove contracts ums.contracts "${words[@]}" "$ums_root"
}

# A trial keeps its cache, so the next one is faster. No other step reads it.
trial() {
  echo "$(date +%T) trial of ums $*"
  ums_words
  records_of "${library[@]}"
  prove theorem ums.trial --trial "$@" "${words[@]}" "$ums_root"
  echo "$(date +%T) ums passes its trial${1:+, given $*}. This is not a verdict."
}

# The commit of this Rattle, for the record
rattle_commit() {
  local commit
  commit=$(git rev-parse HEAD 2> /dev/null) || { echo unknown; return; }
  git diff --quiet HEAD 2> /dev/null || commit+=" with local changes"
  echo "$commit"
}

verdict() {
  local crate theorems=() sources
  rm -f "$port/build/app-proved"
  sources=$(python3 "$port/tools/proof_stamp.py" hash)
  once linux_logic check_linux_logic
  for crate in core os access global alloc heap std; do
    once "$crate.theorem" library_theorem "$crate"
    theorems+=("$state/$crate.theorem")
  done

  ums_contracts
  echo "$(date +%T) ums.theorem"
  ums_words
  contracts_of ums
  fresh_cache ums.theorem
  prove theorem ums.theorem "${words[@]}" "$ums_root"

  echo "$(date +%T) app.theorem"
  app_words
  fresh_cache app.theorem
  prove theorem app.theorem "${words[@]}" "$app_root"

  echo "$(date +%T) the verdict"
  fresh_cache app.verdict
  rattle verdict --crate-name app --output "$state/app.verdict" --threads "$threads" --baseline \
    --logic-hashes "$state/linux.hashes" --checked-logic "$state/checked_linux_logic" "${linux_words[@]}" \
    "${theorems[@]}" "$state/ums.theorem" "$state/app.theorem"
  [ "$(python3 "$port/tools/proof_stamp.py" hash)" = "$sources" ] ||
    die "the port's sources changed during the proof, so it counts for nothing. Run it again"
  install -m 755 "$state/app.verdict" "$port/build/app-proved"
  python3 "$port/tools/proof_stamp.py" write "$sources" "$(rattle_commit)"
  echo "$(date +%T) PROVED: $port/build/app-proved"
}

prepare
"$mode" "${@:3}"

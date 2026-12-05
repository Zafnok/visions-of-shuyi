#!/usr/bin/env bash
# Trims the mutants an earlier push of a pull request caught to those a
# move of its base left alone (ticket 1466). `mutants.yml`'s plan job runs
# it on the list it restored from the Actions cache, before `--iterate`
# reads it.
#
#   scripts/mutants-iterate-trim.sh <dir> <base>
#
# <dir>/previously_caught.txt is the list (one mutant a line, its file
# first: `crates/core/src/x.rs:12:5: replace ...`), <dir>/base.txt the
# merge base it was made on, <base> this run's. On the same base the list
# stays. On another (a merge of main, a rebase), each mutant in a file the
# base move changed (`git diff --name-only <old> <base>`) leaves the list,
# so it is tested again; the rest stay. With no base.txt, or an old base
# this clone doesn't have, the list is emptied and every mutant is tested.
set -euo pipefail

dir=$1
base=$2
list="$dir/previously_caught.txt"
[ -f "$list" ] || exit 0

old=""
[ -f "$dir/base.txt" ] && old=$(tr -d '[:space:]' < "$dir/base.txt")

if [ "$old" = "$base" ]; then
  echo "same base $base: the list stays"
  exit 0
fi
if [ -z "$old" ] || ! git cat-file -e "$old^{commit}" 2>/dev/null; then
  echo "the list's base (${old:-none}) is unknown: every mutant is tested again"
  : > "$list"
  exit 0
fi

touched=$(mktemp)
git diff --name-only "$old" "$base" > "$touched"
before=$(wc -l < "$list")
# By the file, the text before the first colon. getline reads the touched
# files first, so an empty list of them keeps every line.
awk -F: -v touched="$touched" '
  BEGIN { while ((getline line < touched) > 0) drop[line] = 1 }
  !($1 in drop)
' "$list" > "$list.kept"
mv "$list.kept" "$list"
after=$(wc -l < "$list")
echo "base moved $old -> $base: $(wc -l < "$touched") files changed," \
  "$((before - after)) of $before caught mutants tested again"
rm -f "$touched"

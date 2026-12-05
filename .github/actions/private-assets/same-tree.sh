#!/usr/bin/env bash
# Whether a change to the game's pins alone leaves the private content as it
# was (ticket 1464): the effective pin before and after (ADR-0135: the base,
# assets-private.rev, merged with each pin file in assets-private.d/, by
# resolve.sh) has the same root tree. A re-pin of the same files does, and so
# does private-land.yml's fold (`[pin] Land …`), which moves the base to the
# private main and deletes the pin files that main now holds.
#
#   same-tree.sh <game> <base> <head> <private>
#
# <game> is the game's repository with the commits <base> and <head>;
# <private> a repository of the private one, whose remote `origin` can be
# fetched (the caller provides the credentials). Exits 0 when the trees are
# equal, 1 when they differ or can't be compared.
set -euo pipefail

if [ $# -ne 4 ]; then
  echo "usage: same-tree.sh <game> <base> <head> <private>" >&2
  exit 2
fi
game=$1
base=$2
head=$3
dir=$4
here=$(cd "$(dirname "$0")" && pwd)

g() { git -C "$dir" "$@"; }

# The pins at a commit of the game, one a line: the base, then each pin
# file's commit in file-name order, as the private-assets action reads them.
pins_at() {
  git -C "$game" show "$1:assets-private.rev" | tr -d '[:space:]'
  echo
  git -C "$game" ls-tree --name-only "$1" assets-private.d/ | { grep '\.rev$' || true; } | LC_ALL=C sort \
    | while read -r file; do
      git -C "$game" show "$1:$file" | tr -d '[:space:]'
      echo
    done
}

old_pins=$(pins_at "$base")
new_pins=$(pins_at "$head")
# Read loops, not mapfile: macOS's bash 3.2 has none (the tests run there).
old=()
while IFS= read -r line; do old+=("$line"); done <<< "$old_pins"
new=()
while IFS= read -r line; do new+=("$line"); done <<< "$new_pins"
for commit in "${old[@]}" "${new[@]}"; do
  if [ -z "$commit" ]; then
    echo "An empty pin in $base or $head: can't compare." >&2
    exit 1
  fi
done

missing=()
for commit in "${old[@]}" "${new[@]}"; do
  g cat-file -e "$commit^{commit}" 2> /dev/null || missing+=("$commit")
done
if [ ${#old[@]} -eq 1 ] && [ ${#new[@]} -eq 1 ]; then
  # No pin files: the root tree's id is in the commit.
  if [ ${#missing[@]} -gt 0 ]; then
    g fetch -q --depth=1 --filter=tree:0 origin "${missing[@]}"
  fi
  old_commit=${old[0]}
  new_commit=${new[0]}
else
  # Merging the pins needs their history and trees, and a checkout:
  # one of no files, so only a merge's own files are fetched.
  if [ ${#missing[@]} -gt 0 ]; then
    g fetch -q --filter=blob:none origin "${missing[@]}"
  fi
  g config core.sparseCheckout true
  g config core.sparseCheckoutCone false
  info="$(g rev-parse --absolute-git-dir)/info"
  mkdir -p "$info"
  echo "/.same-tree-checks-out-no-files" > "$info/sparse-checkout"
  old_commit=$(bash "$here/resolve.sh" "$dir" "${old[@]}" | tail -n 1)
  new_commit=$(bash "$here/resolve.sh" "$dir" "${new[@]}" | tail -n 1)
fi
old_tree=$(g rev-parse "$old_commit^{tree}")
new_tree=$(g rev-parse "$new_commit^{tree}")
echo "Effective pin $old_commit ($old_tree) -> $new_commit ($new_tree)"
[ "$old_tree" = "$new_tree" ]

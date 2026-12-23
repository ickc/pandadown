# Inside a container of scripts/check-linux: unpacks an archive and runs the
# command on documents of the repository.
#
#     sh run-archive.sh ARCHIVE REPOSITORY OUT
set -eu
dir=$(mktemp -d)
tar -xzf "$1" -C "$dir"
p=$(echo "$dir"/*/pandadown)
"$p" --version > "$3/version"
"$p" -f gfm -t html "$2/README.md" > "$3/readme.html"
"$p" -f commonmark_x -t pfm "$2/README.md" > "$3/readme.md"
"$p" -f pfm -t html "$2/SPEC.md" > "$3/spec.html"
"$p" -f pfm -t json "$2/SPEC.md" > "$3/spec.json"
for f in "$3"/*; do
    [ -s "$f" ] || { echo "empty: $f" >&2; exit 1; }
done

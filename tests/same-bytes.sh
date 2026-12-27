#!/bin/bash
# Two builds of one commit do not differ in a single byte. The second one is made from the beginning, in a copy of the last commit in another folder:  tests/same-bytes.sh site
cd "$(dirname "$0")/.." || exit 1
site="${1:-site}"; W="$(mktemp -d)"; trap 'rm -rf "$W"' EXIT
[ -z "$(git status --porcelain)" ] || { echo "There are changes that are not committed, so the two cannot be the same."; exit 1; }
[ "$(cat "$site/commit.txt")" = "$(git rev-parse HEAD)" ] || { echo "$site was not built from the last commit. First: node tools/build.mjs"; exit 1; }
git clone -q --no-hardlinks . "$W/copy" && (cd "$W/copy" && node tools/build.mjs > "$W/log" 2>&1) || { tail -20 "$W/log"; exit 1; }
diff -r "$site" "$W/copy/site" || { echo "The two builds differ."; exit 1; }
if command -v sha256sum > /dev/null; then check=(sha256sum -c --quiet); else check=(shasum -a 256 -c -s); fi
(cd "$site" && "${check[@]}" SHA256SUMS) || { echo "SHA256SUMS does not fit."; exit 1; }
echo "$(find "$site" -type f | wc -l | tr -d ' ') files, the same bytes in both builds"

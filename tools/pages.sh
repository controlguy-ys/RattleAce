#!/bin/bash
# pages.sh : puts the game of the last commit on the branch gh-pages, which GitHub Pages serves
set -e; cd "$(dirname "$0")/.."; export GIT_INDEX_FILE="$(git rev-parse --absolute-git-dir)/pages.index"; trap 'rm -f "$GIT_INDEX_FILE"' EXIT
git read-tree HEAD:web; git rm -q --cached frame.html view.html
git read-tree --prefix=third_party/ HEAD:third_party
# Pages would otherwise run the files through Jekyll.
git update-index --add --cacheinfo "100644,$(git hash-object -w --stdin < /dev/null),.nojekyll"
git fetch -q origin; old=$(git rev-parse -q --verify refs/remotes/origin/gh-pages || true)
new=$(git commit-tree "$(git write-tree)" ${old:+-p $old} -m "Game of $(git rev-parse --short HEAD)")
git push origin "$new:refs/heads/gh-pages"

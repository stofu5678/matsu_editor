#!/usr/bin/env bash
# Indexes the built help with Pagefind and checks that both languages were indexed (ADR-0031, ADR-0037). Run it from
# the root of the repository. pagefind must be on PATH (tools/help/install-tools.sh).
#
#   tools/help/index.sh <site folder printed by tools/help/build.sh>
#
# Only <main> (the page itself, not the sidebar) is indexed. Pagefind makes an index for each language that it finds
# in <html lang>, all in the folder pagefind/ of the site, and its search page uses the one of its own language.
set -euo pipefail

site=${1:?site folder}
pagefind --site "$site" --root-selector main
python3 .github/scripts/help-check-index.py "$site" 'このヘルプについて' 'About this help'

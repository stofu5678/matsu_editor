#!/usr/bin/env bash
# Builds the help of docs/help/ with mdBook and checks that its main pages exist: the Japanese book at the top of the
# site, the English one in its folder en/ (ADR-0037). Run it from the root of the repository. mdbook must be on PATH
# (tools/help/install-tools.sh). Prints the folder of the built site (the one with index.html at its top) and, when
# GITHUB_OUTPUT is set, writes it there as `site=`.
set -euo pipefail

mdbook build docs/help
site=target/help
if [ -f target/help/html/index.html ]; then site=target/help/html; fi
# The same book.toml with the English texts and pages. mdBook reads MDBOOK_<TABLE>__<KEY> as a setting. This comes
# second: mdBook empties the folder that it writes to. With one output, the pages are at the top of that folder.
MDBOOK_BOOK__SRC=en MDBOOK_BOOK__LANGUAGE=en MDBOOK_BOOK__TITLE='MATSU Editor Help' \
  MDBOOK_BOOK__DESCRIPTION='How to use MATSU Editor' \
  mdbook build docs/help --dest-dir "${PWD}/${site}/en"

for book in "${site}" "${site}/en"; do
  for page in index.html about.html print.html find.html; do
    test -f "${book}/${page}" || { echo "::error::${book}/${page} was not built"; exit 1; }
  done
  # search.html: print.html without its automatic print call, for the search of the app (it opens it and uses
  # Ctrl+F). The script fails if mdBook no longer has the call to remove.
  python3 -I tools/help/make-search-page.py "${book}"
done
echo "site=${site}"
if [ -n "${GITHUB_OUTPUT:-}" ]; then
  echo "site=${site}" >> "$GITHUB_OUTPUT"
fi

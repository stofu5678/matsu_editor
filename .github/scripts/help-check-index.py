#!/usr/bin/env python3
"""Checks that Pagefind indexed the help in both languages, each apart (ADR-0031, ADR-0037).

usage: help-check-index.py <site folder that holds pagefind/> <words of the Japanese page about.html> <the same of en/about.html>

The Japanese book is at the top of the site, the English one in en/. Pagefind writes one file for the text of each
page (pagefind/fragment/<language>_<hash>.pf_fragment), a gzip stream with a 12-byte header ("pagefind_dcd") and
JSON in it, so the language that a page was indexed in and its address can be compared. Python 3 standard library only.
"""

import glob
import json
import os
import sys
import zlib

HEADER = b"pagefind_dcd"


def unpack(path):
    """The page in a fragment file: a dictionary with the keys `url` and `content`."""
    with open(path, "rb") as f:
        data = zlib.decompress(f.read(), 16 + zlib.MAX_WBITS)
    return json.loads(data.removeprefix(HEADER))


def main():
    site, words = sys.argv[1], {"ja": sys.argv[2], "en": sys.argv[3]}
    pagefind = os.path.join(site, "pagefind")
    with open(os.path.join(pagefind, "pagefind-entry.json"), encoding="utf-8") as f:
        languages = json.load(f)["languages"]
    print("languages:", {name: entry["page_count"] for name, entry in languages.items()})
    if set(languages) != set(words):
        sys.exit(f"error: Pagefind has the languages {sorted(languages)}, not {sorted(words)}")

    for language, word in words.items():
        fragments = glob.glob(os.path.join(pagefind, "fragment", f"{language}_*"))
        pages = {page["url"]: page["content"] for page in map(unpack, fragments)}
        if not pages:
            sys.exit(f"error: Pagefind has no pages in {language!r}")
        wrong = sorted(url for url in pages if url.startswith("/en/") != (language == "en"))
        if wrong:
            sys.exit(f"error: pages of the other language are in the index of {language!r}: {wrong[:5]}")
        about = "/en/about.html" if language == "en" else "/about.html"
        if word not in pages.get(about, ""):
            sys.exit(f"error: {word!r} is not in the text of {about}")
        print(f"ok: {len(pages)} pages in {language!r}, {about} holds {word!r}")


main()

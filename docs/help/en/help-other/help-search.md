<!-- ja: 600a47aa8dea3432 -->
# Search Help by Keyword

Opens a page in the browser where you can look for a word in the help.

- Function name: `F_HELP_SEARCH`
- Menu: Help → Search Help by Keyword
- Default key: `Alt+Shift+F1` (`Option+Shift+F1` on macOS)
- Macro: `HelpSearch()` (no arguments; not recorded in key macros)

## Behavior

What is opened depends on whether the help that comes with the program is there (the places and the language of the help are the same as for [Open Help Contents](help-contents.md)).

- **When the help is there**: opens the version that has the whole help on one page (`search.html`, which has the same contents as `print.html` but does not show the print dialog when it opens). The status bar shows "Opened the whole help as one page. Use the search of the browser (Ctrl+F) to find the word" (on macOS, the message has Command+F), so search with `Ctrl+F` (`Command+F` on macOS). You do not need to log in.
- **When the help is not there** (also an old package without `search.html`): opens the search page of the help published on GitHub Pages (<https://stofu5678.github.io/matsu_editor/find.html>, in English <https://stofu5678.github.io/matsu_editor/en/find.html>). The selected text (or the word at the cursor if nothing is selected) is put into the search box, and the search starts as soon as the page opens (for example, `find.html?q=grep`). The status bar shows no message. It cannot be opened without a network connection. You do not need to log in. The word goes to GitHub Pages as a part of the URL that is opened (because the browser opens that page). It is sent nowhere else.

The help on your computer does not use the search page of Pagefind. The reason is that browsers do not seem to allow a page opened as a file (`file://`) to read its own index (this has not been checked). It is decided that MATSU Editor has no server for the search (ADR-0031).

## Differences from SAKURA Editor

SAKURA Editor opens its own help file at the page with the index. MATSU Editor has no index. Instead, it uses the one-page version on your computer or the search page on the web, as described above.

There are other functions that look up a word of the document in a help file. See [External Help 1](ext-help1.md) and [External HTML Help](ext-html-help.md).

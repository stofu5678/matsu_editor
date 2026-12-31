<!-- ja: fc498f24a119e5dc -->
# Copy Selection as Colored HTML

Copies the selected text as HTML, with the colors and text styles of the screen.

| Function name | Menu | Macro | Description |
|---|---|---|---|
| `F_COPY_COLOR_HTML` | Edit → Advanced Editing → Copy Selection as Colored HTML | `CopyColorHtml()` | HTML with colors |
| `F_COPY_COLOR_HTML_LINENUMBER` | Edit → Advanced Editing → Copy Selection as Colored HTML with Line Numbers | `CopyColorHtmlWithLineNumber()` | HTML with colors and the line number before each line |

Neither has a default key.

## Behavior

- The selected range becomes HTML inside a `<pre>`, with the colors and text styles (bold and so on) of the type of the document.
- The clipboard gets the source of the HTML as text and, at the same time, the HTML format of the OS. An application that can paste HTML gets the text with colors. An application that takes only text gets the source of the HTML.

- When nothing is selected, nothing is copied.
- With a box selection, only the columns inside the box are copied from each line.
- Tabs are written as tabs. No font is given in the `<pre>`, so even if you edit with a proportional font, the widths of the characters and the tabs depend on the font of the application that opens the HTML (the same as in SAKURA Editor). The search highlight color is on the same characters as on the screen.

## What is not possible yet

On Linux, the HTML format of the clipboard is not available, and the source of the HTML is put there as text. The Linux version of GPUI, which MATSU Editor uses, can put only text (`text/plain`, `UTF8_STRING`) on the clipboard and has no way to add `text/html` (on both X11 and Wayland).

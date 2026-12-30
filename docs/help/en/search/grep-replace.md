<!-- ja: 0dd70a7d50997f10 -->
# Grep Replace

Finds and replaces text in several files in a folder. The files are rewritten.

- Menu: Search → Grep Replace... (opens the panel)
- Default key: none
- Macro: `GrepReplace(pattern, replacement, files, folder, flags, encoding)` (function name `F_GREP_REPLACE`). The function name that opens the panel is `F_GREP_REPLACE_DLG`. It is not recorded in key macros

## Panel

It is the panel of [Grep](grep.md) with these differences.

- **Find what** is the text to replace, and a **Replace with** field is added below it.
- **Current text** cannot be selected (as in SAKURA Editor). The text being edited can be replaced only when a macro or the command line passes `:HWND:` in the **Filters** field (see below).
- The button that starts it is **Replace**.
- These items are added.

| Item | Meaning |
|---|---|
| Replace with clipboard | Uses the text on the clipboard instead of the replacement text (it is off again each time the panel opens). When the clipboard has no text, a message box says "There is no valid data in the clipboard!" |
| Make backup | Keeps the file as it was before the change as `file name.skrold` (on by default). An earlier backup is replaced with the new one after the new content is in place |

When the text to replace is empty, a message box says "Please supply the text to replace first."

The access keys (`Alt` and a letter) work as in [Grep](grep.md). This panel adds **Find what(N)** and **Replace with(Z)** (which move to the input field), **Replace with clipboard(V)** and **Make backup(B)**, and the button **Replace(R)**.

## Behavior

- Only files with a match are rewritten. The result window shows what was replaced and, at the end, "N items replaced."
- When the replacement has a character that the encoding of a file does not have, that file is not rewritten (SAKURA Editor writes `?` instead of the character).
- When another program writes to a file between reading and replacing (its length or modification time changed, it is gone, or it is another file now), that file is not rewritten. The result shows "The file was changed during the replacement, so it was not replaced.", the original file stays as it is, and no backup is made (the replacement goes on with the other files). A write of the same length within one tick of the modification time cannot be noticed.
- The backup files of a replacement (`.skrold`) are not searched in the same Grep.

## Differences from SAKURA Editor

- The text being edited (`:HWND:`) is replaced too. The replacement is made in that document in one operation when the search is finished (and one undo takes it back). When the document changes during the search, nothing is replaced, and the result window says so. A document that is still loading a huge file cannot be replaced until it is loaded (a message box says so). SAKURA Editor replaces nothing and only shows the number of replacements.
- When a regex (such as `\n`) matches the line break at the end of a line, the line break is replaced too. For example, replacing line breaks with nothing joins the lines. Be careful when you use this. An older note in `docs/sakura-gaps.md` said that a match with a line break is not replaced, but the code and its test (`a_regular_expression_for_the_line_break_joins_the_lines`) replace it, and this page follows the code.
- Files so large that they are read in parts (huge files) are not loaded as a whole. They are read line by line and replaced while a new file is written. This takes only as much memory as the longest line. The result shown, the number of replacements and the content written are the same as for a small file. A line of more than 64 MiB is neither searched nor replaced. It stays as it is, and the result says so. When you stop the replacement or a file cannot be written, the original file stays as it was.

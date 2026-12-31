<!-- ja: 2282c0be8999bb85 -->
# Copy with a Chosen Line Ending

Copies the selection to the clipboard with all line endings made the same. The following three functions differ only in the line ending.

| Function name | Menu | Key | Macro | Line endings of the copied text |
|---|---|---|---|---|
| `F_COPY_CRLF` | Edit → Copy Using CRLF | `Shift+F8` | `CopyCRLF()` | All CRLF |
| `F_COPY_LF` | Edit → Copy Using LF | None | `CopyLF()` | All LF |
| `F_COPY_CR` | Edit → Copy Using CR | None | `CopyCR()` | All CR |

## Behavior

- This is the same operation as [Copy](copy.md), but the line breaks of the copied text are changed to the chosen line ending. The document does not change.
- When you copy a box selection, each line also ends with the chosen line ending.

## Differences from SAKURA Editor

SAKURA Editor has only `F_COPY_CRLF`. **Copy Using LF** and **Copy Using CR** were added by MATSU Editor, for editing across different OSes.

In SAKURA Editor, each line of a copied box selection always ends with CRLF. In MATSU Editor, the lines copied with **Copy Using LF** end with LF, and those copied with **Copy Using CR** end with CR.

## Icons

All three have an icon in the menu and on the Toolbar. The picture of **Copy Using CRLF** is the one of SAKURA Editor. SAKURA Editor has no pictures for **Copy Using LF** and **Copy Using CR**, so MATSU Editor uses pictures it made: the picture of **Copy Using CRLF** with a small white plate that says "LF" or "CR" at the bottom right.

You can also put these two on the Toolbar, from the category **Clipboard related** on the **Toolbar** page of **Common Settings**. The numbers of the buttons are 482 (LF) and 483 (CR), which follow the table of SAKURA Editor (up to 481). These two pictures do not change even if you use `my_icons.bmp`.

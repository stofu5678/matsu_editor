<!-- ja: 2b1c5bbccb58ad13 -->
# DIFF Differences

Compares the current document with another file (or another open document) line by line and marks the lines that differ. The **Search** menu has 4 functions for this.

| Function | Menu | Default key | Macro (function name) |
|---|---|---|---|
| DIFF Differences... | DIFF Differences... | None | `DiffDialog` (`F_DIFF_DIALOG`) |
| Next Difference | Next Difference | None | `DiffNext` (`F_DIFF_NEXT`) |
| Prev Difference | Prev Difference | None | `DiffPrev` (`F_DIFF_PREV`) |
| Reset All Differences | Reset All Differences | None | `DiffReset` (`F_DIFF_RESET`) |

The macro that compares without the panel is `Diff(file, flags)` (`F_DIFF`).

## DIFF Differences...

Opens the panel. You compare with **Using External File** (type the name of the file, or choose it with **Browse**) or with **Other Open Editor Files** (choose an open document by its name). When there are other open documents, the latter is selected at first.

| Item | Meaning |
|---|---|
| Case Insensitive | Ignores the difference between upper case and lower case |
| Ignore Whitespace | Ignores all differences in whitespace |
| Ignore Whitespace Changes | Ignores differences in the amount of whitespace |
| Ignore Blank Lines | Ignores differences in blank lines |
| Convert tabs to spaces | You can turn it on, but it has no effect on the marks in the current MATSU Editor (tabs and spaces are compared as different characters). This differs from SAKURA Editor |
| Editor File is...: New File / Old File | Whether the current document is the new or the old one |
| Show message if not found | Also shows a message box when Next Difference or Prev Difference finds nothing |
| Restart search from beginning(end) | Next Difference and Prev Difference go on from the other end when they reach one end |
| Show message if no differences found | When there is no difference, a message box says "No differences were found by DIFF." |

When you press OK, the lines of the current document that differ from the other one get marks. When you compare with an open document, its text is compared as it is on the screen, including changes that are not saved.

The kinds of marks are added, changed and deleted. The marks belong to the document and stay on their lines when an edit adds or removes lines (like bookmarks). In a macro, `GetLineAttribute` returns them for type 3 (1 added, 2 changed, 3 deleted, 4 deleted after the end of the document).

When the other file is not found, a message box says "DIFF command failed." and then the reason. A binary file is refused with "The file to be used for comparison appears to be a binary file."

Huge documents are not compared (when either side is at least as large as the size in the huge file settings, or 256 MiB or more). A message box tells you so.

## Next Difference and Prev Difference

When there are no marks, these two and **Reset All Differences** are grayed out in the menu.

They move to the next (previous) line with a mark. They work like **Next Bookmark** in [Bookmark](bookmark.md): while the selection is locked, the move extends the selection, at the ends they follow **Restart search from beginning(end)**, and when nothing is found they say "No difference was found forward (↓)." ("... backward (↑)." for the previous difference).

## Reset All Differences

Removes all marks of the document.

## Comparing without the panel (the `Diff` macro)

The name of the file is required. The flags are the sum of the following values, and 0 when omitted.

| Value | Meaning |
|---|---|
| 0x0001 | Case Insensitive |
| 0x0002 | Ignore Whitespace |
| 0x0004 | Ignore Whitespace Changes |
| 0x0008 | Ignore Blank Lines |
| 0x0010 | Convert tabs to spaces (the value is accepted, but the comparison does not change) |
| 0x0020 | The current document is the old file |
| 0x0040 | Tells you when there is no difference |

## Access keys

A letter like `(C)` after the name of a control is its access key, used together with `Alt`. Hold down `Alt` and press the letter to press the button or switch the check box. The letter of a grayed out control does nothing. Access keys also work while you are in an input field, and the letter is not typed. **OK** is `Alt+O` (as in SAKURA Editor). The letters are the same as in **DIFF Differences** of SAKURA Editor.

## Differences from SAKURA Editor

- SAKURA Editor writes the two documents to temporary files and runs the external `diff.exe`. MATSU Editor uses no external program and finds the differences itself.
- **Convert tabs to spaces** is among the options, but has no effect on the comparison.
- There is no help button.

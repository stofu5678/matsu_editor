<!-- ja: 63846e62216bb54d -->
# Paste

Inserts the text of the clipboard in place of the selection (or at the cursor when there is no selection).

## How to run it

- Menu: Edit → Paste
- Key: `Ctrl+V`, `F9`, `Shift+Ins`. On macOS, `Cmd+V` works as well
- Macro: `Paste(option)`
- Function name: `F_PASTE`

## Behavior

- When the clipboard has no text, the warning sound is played and nothing changes.
- A line copy (a line taken without a selection by [Copy](copy.md) or [Cut](cut.md)) goes to the start of the line, wherever the cursor is in it. If there is a selection, the selection is deleted first. However, during a box selection it does not go to the start of the line but into each line, as described below for box selections. When it was put at the start of the line, the cursor stays on the character it was on. If the copied text has no line break at its end, a line break with the line ending of the document is added (if the document has no line break yet, the line ending of the OS: CRLF on Windows, LF elsewhere).
- Text copied with a box selection is pasted as a box (the same as [Paste Box](paste-box.md)). This is also so during a box selection, and all lines of the clipboard are inserted. If you set the key `bAutoColmnPaste` of the settings file (`matsu.ini`) to 0, it is pasted as normal text (the default is 1; SAKURA Editor has no item on its screen for it either). If you add `0x10` or `0x20` to `option` of the macro, the text is pasted as a box (`0x10`) or as normal text (`0x20`), whatever the setting is. If both are given, `0x10` wins.
- When you paste normal text (not copied as a box) during a box selection, the first line of the text is inserted in each line of the box, before the selected characters. The selected characters are not deleted (in insert mode).
- By default, line endings are not converted. If you turn on **Convert line endings when pasting** on the **Editing** page of **Common Settings**, they are changed to the line ending of the document.

## The macro argument option

`option` is the sum of the following values. If you omit it, the settings in **Common Settings** are used (for `0x10` and `0x20`, `bAutoColmnPaste`).

| Value | Meaning |
|---|---|
| `0x01` | Convert all line endings to the line ending of the document |
| `0x02` | Do not convert the line endings |
| `0x04` | Paste a line copy at the start of the line |
| `0x08` | Paste a line copy at the cursor |
| `0x10` | Paste a box copy as a box |
| `0x20` | Paste a box copy as normal text |

## Related pages

[Paste Box](paste-box.md), [Copy](copy.md)

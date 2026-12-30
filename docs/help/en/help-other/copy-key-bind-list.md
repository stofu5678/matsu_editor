<!-- ja: bc9b38195724eea3 -->
# Copy Key Assignment List

Puts the current key assignment on the clipboard as text in the form of a table.

- Function name: `F_CREATEKEYBINDLIST`
- Menu: Help → Copy Key Assignment List
- Default key: `Ctrl+Q` (`Control+Q` on macOS)
- Macro: `CopyKeyBindList()` (no arguments; recorded in key macros)

## The text

It is a table separated by tabs. The lines end with CR and LF.

1. The first line has the headings: "Key", "Function", "Macro Function", "Function No.", "Recordable as Key Macro?"
2. The second line is the separator `-----`
3. From the third line on, there is one line for each key that has a function

| Column | Contents |
|---|---|
| Key | The name of the key, such as `Ctrl+C`. The modifier keys come in the order `Shift+` `Ctrl+` `Alt+` |
| Function | The name of the function on the **Key Assignment** page of **Common Settings**. If there is no name, `---Undefined Name-----` |
| Macro Function | The name to call it from a macro. Empty if there is none |
| Function No. | The code of the function (30602 for `F_COPY`) |
| Recordable as Key Macro? | `○` if the function is recorded in key macros, `×` if it is not |

- The lines are in the order of the combinations of the modifier keys: first the lines without a modifier key, then `Shift`, `Ctrl`, `Shift+Ctrl`, `Alt`, `Shift+Alt`, `Ctrl+Alt` and `Shift+Ctrl+Alt`. Inside each of them, they are in the order of the table of keys.
- A combination of keys without a function has no line.
- The list is made from the current key assignment (the table with your changes in **Common Settings**), not from the standard table.

Nothing is written into the document. Paste to put the table into a document.

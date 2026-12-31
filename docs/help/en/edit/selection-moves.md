<!-- ja: 102cad7f68614575 -->
# Moving the Selection

These are the functions of the submenu Edit → Selection that move and select, such as **Select 2 Lines Above**. They go to the same places as [Cursor Movement](cursor-moves.md) and extend the selection by that movement.

The selection starts at the cursor position before the movement. If there is already a selection, its start stays fixed and the end at the cursor moves.

**Begin Selection**, **Select Word at Cursor** and **Select All** are in the same submenu ([Begin Selection](begin-select.md), [Select Word at Cursor](select-word.md), [Select All](select-all.md)).

## List

| Function name | Menu | Key | Macro | Extends to |
|---|---|---|---|---|
| `F_UP2_SEL` | Select 2 Lines Above | `Ctrl+Shift+↑` | `Up2_Sel()` | 2 lines up |
| `F_DOWN2_SEL` | Select 2 Lines Below | `Ctrl+Shift+↓` | `Down2_Sel()` | 2 lines down |
| `F_WORDLEFT_SEL` | Select to Left Side of Word | `Ctrl+Shift+←` | `WordLeft_Sel()` | The left of the word |
| `F_WORDRIGHT_SEL` | Select to Next Word | `Ctrl+Shift+→` | `WordRight_Sel()` | The next word |
| `F_GOPREVPARAGRAPH_SEL` | Select to Previous Paragraph | None | `GoPrevParagraph_Sel()` | The previous paragraph |
| `F_GONEXTPARAGRAPH_SEL` | Select to Next Paragraph | None | `GoNextParagraph_Sel()` | The next paragraph |
| `F_GOLINETOP_SEL` | Select to Start of Wrapped Line | `Shift+Home` | `GoLineTop_Sel(flags)` | The start of the line |
| `F_GOLINEEND_SEL` | Select to End of Wrapped Line | `Shift+End` | `GoLineEnd_Sel()` | The end of the line |
| `F_1PageUp_Sel` | Select 1 Page Up | `Shift+PageUp` | `PageUp_Sel(lines)`, `1PageUp_Sel(lines)` | 1 page up |
| `F_1PageDown_Sel` | Select 1 Page Down | `Shift+PageDown` | `PageDown_Sel(lines)`, `1PageDown_Sel(lines)` | 1 page down |
| `F_GOFILETOP_SEL` | Select to Top of File | `Ctrl+Shift+Home` | `GoFileTop_Sel()` | The start of the document |
| `F_GOFILEEND_SEL` | Select to End of File | `Ctrl+Shift+End` | `GoFileEnd_Sel()` | The end of the document |
| `F_MODIFYLINE_NEXT_SEL` | Select to Next Modified Line | None | `GoModifyLineNext_Sel()` | The next modified line |
| `F_MODIFYLINE_PREV_SEL` | Select to Prev Modified Line | None | `GoModifyLinePrev_Sel()` | The previous modified line |

Where each function goes is described in [Cursor Movement](cursor-moves.md) and [Function List Marks and Moving to Modified Lines](marks.md).

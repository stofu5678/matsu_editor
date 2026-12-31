<!-- ja: 506b2ccbb3c0ff4c -->
# Common Settings: Editing

Sets copy and paste, overwrite mode, drag and drop, the folder where the file dialogs start, and so on. The keys are in the `[Common]` section.

## Copy

| Item | Key | Default | Behavior |
|---|---|---|---|
| Add line breaks at wraps when copying | `bAddCRLFWhenCopy` | Off | Copying and cutting add a line break at the end of wrapped lines too |
| Cancel selection after copying | `bCopyAndDisablSelection` | Off | The selection ends after copying |
| Selectionless copy copies current line | `bEnableNoSelectCopy` | On | Copying and cutting with nothing selected work on the line of the cursor |
| Pasting a Line pastes at start of line | `bEnableLineModePaste` | On | Text that was copied as a line is pasted at the start of the line |
| Convert line endings when pasting | `bConvertEOLPaste` | Off | Changes the line endings of the pasted text to those of the document |

## Drag'n'Drop

| Item | Key | Default | Behavior |
|---|---|---|---|
| Drag'n'Drop editing | `bUseOLE_DragDrop` | On | You can move or copy the selected text by dragging it with the mouse. You can also drop text from elsewhere on the view |
| Allow dragging text from here | `bUseOLE_DropSource` | On | Pressing the mouse button on the selection and moving starts a drag. This can be used only when the item above is on |

## Overwrite Mode

| Item | Key | Default | Behavior |
|---|---|---|---|
| Don't overwrite existing line breaks | `bNotOverWriteCRLF` | On | Typing at the end of a line in overwrite mode inserts the character and does not delete the line break |
| Keep columns aligned when overwriting | `bOverWriteFixMode` | Off | When a character is overwritten with one of another width, the difference is filled with spaces |
| Delete the box selection when typing over it | `bOverWriteBoxDelete` | Off | Typing on a box selection in overwrite mode deletes the selection |

## URL Selection

| Item | Key | Default | Behavior |
|---|---|---|---|
| Clicking selects whole URL | `bSelectClickedURL` | On | A click on a URL selects that URL |

## Initial Folder for File Dialog

| Item | Key | Default |
|---|---|---|
| Current Folder | `eOpenDialogDir` (0) | Selected |
| Recently Used Folder | `eOpenDialogDir` (1) | |
| Specific Folder | `eOpenDialogDir` (2) | |
| Name of the specific folder | `szOpenDialogSelDir` | `%Personal%\` |
| Vista style File Dialog | `bVistaStyleFileDialog` | Not available |

The field of the specific folder and its `...` button can be used only when **Specific Folder** is chosen.

GPUI shows the file dialogs of MATSU Editor, and on Windows they always have the Vista style. There is nothing to switch to, so this item is not available.

## Other

| Item | Key | Default | Behavior |
|---|---|---|---|
| Enable the line endings NEL, PS and LS | `bEnableExtEol` | Off | Treats NEL, PS and LS as line breaks |
| Lock the selection in box select moves | `bBoxSelectLock` | On | Sets whether the selection is locked when a key for box selection (such as **(Box Sel.) Cursor Up**) starts a box selection. When on, the normal movements that follow (such as the arrow keys without Shift) extend the box too. When off, a normal movement ends the box selection. It has no effect on the keys used in the middle of a box selection, on the mouse (dragging with Alt) or on **Begin Box Selection** |

## Keys that are only in the settings file

| Item | Key | Default | Behavior |
|---|---|---|---|
| Always paste the text of a box copy as a box | `bAutoColmnPaste` | 1 | Pastes text that was copied from a box selection as a box. With 0, it is pasted as normal text (`0x10` and `0x20` of the argument of `Paste` come first). SAKURA Editor has no item on the screen for it either: it is only in the settings file. Closing the dialog with OK does not change the value |

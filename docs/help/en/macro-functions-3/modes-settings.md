<!-- ja: f1e74bc203e0971c -->
# Mode and Setting Functions

These functions set the input mode, the encoding and the line ending, which bars are shown, the document type, the font, the wrapping and others.

## Table

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `ChgmodINS` | None | None | Switches between insert mode and overwrite mode | Yes | Each document has its own mode, not the program |
| `ChgCharSet` | Integer (encoding; omitted, -1 and 99 mean "not given"), integer (BOM; other than 0 adds it) | None | Sets the encoding and the BOM for saving. The characters are not converted, and the document does not become modified. If no encoding is given, you choose it in a dialog. | Yes | For an encoding that cannot have a BOM, the BOM argument has no effect |
| `ChgmodEOL` | Integer (type of the line ending: 1 CRLF, 3 LF, 4 CR, 5 NEL, 6 LS, 7 PS) | None | Sets the line ending that Enter types to the given type | Yes | Numbers other than 1, 3, 4, 5, 6 and 7 do nothing (and show no message). A normal save does not convert the line endings of the lines. |
| `CancelMode` | None | None | Cancels the selection, the selection lock and the box selection. The cursor does not move. | Yes | None recorded |
| `ShowToolbar` | None | None | Shows or hides the toolbar | No | The setting is `bDispTOOLBAR` in `[Common]`. All windows follow it. |
| `ShowFunckey` | None | None | Shows or hides the function key bar | No | The setting is `bDispFUNCKEYWND` in `[Common]`. All windows follow it. |
| `ShowTab` | None | None | Shows or hides the tab bar | No | It shows or hides the tab bar. When windows are set to be grouped (`bDispTabWndMultiWin` in `[Common]` is not 1), the arrangement changes too: when the tab bar is shown, the documents of all windows gather as tabs of one window, and when it is hidden, each tab gets a window of its own. With `bDispTabWndMultiWin=1`, they do not gather. The setting is written to `[Common]`. |
| `ShowStatusbar` | None | None | Shows or hides the status bar | No | Changes only this window, and is not written to the settings file |
| `ShowMiniMap` | None | None | Shows or hides the minimap | No | The setting is `bDispMiniMap` in `[Common]`. All windows follow it. |
| `TypeList` | None | None | Opens the File Type List dialog, and applies the type that you choose to this document | No | None recorded |
| `ChangeType` | Integer (number of the type: the type number + 1; 0 keeps the current type and fixes it) | None | Applies a document type only for as long as this window shows the document | No | A macro can give only an integer. The name of a type (a string) is not accepted as the argument of a macro. |
| `OptionType` | None | None | Opens File Type Settings for the type of this document | No | None recorded |
| `OptionCommon` | None | None | Opens Common Settings. It starts at the page that you used last. | No | None recorded |
| `SelectFont` | None | None | Opens the font dialog, and makes the font that you choose the common font of all windows | No | You can also choose fonts that are not fixed-pitch (the characters are laid out by their widths, see [Font Settings](../common-settings/menu-font.md)). A window whose File Type Settings have a font of their own keeps that font. |
| `SetFontSize` | Integer (size in 1/10 points; with 0, the next argument decides), integer (zoom steps, when the size is 0), integer (what to change: 0 the common font, 1 the font of the type, 2 only this window) | None | Sets the size of the font. With size 0, moves by that number of steps in the zoom table. | Yes | Only TrueType fonts change. When the last argument is not 0 to 2, or when the size and the steps are both 0, it does nothing. 0 and 1 write the settings file, and all windows that use the font follow. The rest of the macro runs first, and then the setting changes. |
| `WrapWindowWidth` | None | None | Switches the wrap column in this order: the width of the window, the greatest column, the column of the document type | No | None recorded |
| `OptionFavorite` | None | None | Opens the Manage History window | No | None recorded |
| `SetMsgQuoteStr` | String (quotation mark) | None | Sets the quotation mark that "Copy Selected Lines as Quotation" adds at the start of each line | No | Up to 31 characters (UTF-16 units), and the rest is cut. The value is used in all windows during the session, and is not written to the settings file. |
| `TextWrapMethod` | Integer (how to wrap: 0 do not wrap, 1 the column of the document type, 2 the right edge of the window) | None | Sets how to wrap, as a temporary setting of this view only | Yes | When it is the same as now, or when the number is not 0 to 2, does nothing |
| `SelectCountMode` | Integer (0 switch, 1 characters, 2 bytes) | None | Sets the unit in which the status bar counts the selection, for this window | Yes | It is not written to Common Settings. Numbers other than 0 to 2 do nothing. |

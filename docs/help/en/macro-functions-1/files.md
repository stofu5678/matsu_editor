<!-- ja: 1f1dd739cca4fd78 -->
# Macro Functions (1): Files

Tables of the functions that create, open, save, close, re-open and print files and quit the program, and of the functions that read and write files directly. The common rules are at the [start of this chapter](index.md).

Of the functions in these tables, key macros record only `FileReopen` and its relatives, and `ExecDatabaseChoice`. The others leave nothing in the recording when you run them while recording.

The return value is "None" in all rows (they return no value).

## New, open, save and close

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `FileNew` | None | None | Opens an untitled document in a new window. When windows are grouped in tabs, opens a new tab. | No | No difference |
| `FileOpen` | 1 file name (string), 2 encoding (number; 99, automatic detection, if omitted), 3 View Mode (number; other than 0 opens in View Mode; 0 if omitted), 4 default name (string; where the open dialog starts) | None | Opens a file. If the file name is an empty string, shows the open dialog. If the document of this window is untitled and unmodified, the file is read into this window. Otherwise it is read into a new window (a tab when tabs are used). If the file is already open, its window is brought to the front. | No | The macro waits until the file is read, also when it is read into a new window. In a macro, a call without any argument is an error (from a key or a menu, a call without arguments shows the open dialog). |
| `FileSave` | None | None | Saves the document over its file. For a document without a file, asks for a name. | No | An unmodified document is not written. In View Mode, the document cannot be saved to its own file. |
| `FileSaveAll` | None | None | Saves all windows without asking. Documents without a file are not saved. | No | No difference |
| `FileSaveAsDialog` | 1 default file name (string), 2 encoding (number; omitted or 99 keeps the current one), 3 line ending (number; 0 or omitted does not change it, 1 CRLF, 2 LF, 3 CR) | None | Shows the save dialog and saves under the name that you choose | No | When the encoding (other than 99) or the line ending (other than 0) is given as an argument, the fields for them in the dialog, and the small dialog that asks for the encoding, are not shown. The 1st argument is the name that the dialog offers, and a folder in it is where the dialog starts. |
| `FileSaveAs` | 1 file name (string; required), 2 encoding (number; omitted or 99 keeps the current one), 3 line ending (number; 0 or omitted does not change it, 1 CRLF, 2 LF, 3 CR) | None | Saves under that name without a dialog | No | An empty file name is an error. When the encoding changes, the BOM follows the default of the encoding before the change (a UTF-16 file saved as UTF-8 gets a BOM; SAKURA Editor does the same). A file with mixed line endings is saved as it is, without asking. |
| `FileClose` | None | None | Closes the file and leaves an untitled document. If there are changes, asks first whether to save them. | No | No difference |
| `FileCloseOpen` | None | None | Closes the file and opens another file in the same window. If there are changes, asks first whether to save them. If you cancel the open dialog, the file stays open. | No | No difference |

## Re-opening

The next 10 functions read the open file again with a given encoding. All of them have this one argument.

- 1 skip the question (number). With 0 or if omitted, asks whether to reload when a document with a file has changes. With any other number, does not ask.

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `FileReopen` | 1 skip the question (number) | None | Reads the file again with the current encoding | Yes | No difference |
| `FileReopenSJIS` | 1 skip the question (number) | None | Reads the file again as Shift_JIS | Yes | No difference |
| `FileReopenJIS` | 1 skip the question (number) | None | Reads the file again as JIS | Yes | No difference |
| `FileReopenEUC` | 1 skip the question (number) | None | Reads the file again as EUC | Yes | No difference |
| `FileReopenLatin1` | 1 skip the question (number) | None | Reads the file again as Latin1 | Yes | No difference |
| `FileReopenUNICODE` | 1 skip the question (number) | None | Reads the file again as UTF-16 (little endian) | Yes | No difference |
| `FileReopenUNICODEBE` | 1 skip the question (number) | None | Reads the file again as UTF-16 (big endian) | Yes | No difference |
| `FileReopenUTF8` | 1 skip the question (number) | None | Reads the file again as UTF-8 | Yes | No difference |
| `FileReopenCESU8` | 1 skip the question (number) | None | Reads the file again as CESU-8 | Yes | No difference |
| `FileReopenUTF7` | 1 skip the question (number) | None | Reads the file again as UTF-7 | Yes | No difference |

With all of them, the cursor stays at its position. In a document without a file, nothing is read again and only the encoding changes.

## Printing

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `Print` | None | None | Opens Print Preview and then shows the print dialog of the OS. After printing, the preview closes. If you cancel the dialog, the preview stays open. | No | No difference |
| `PrintPreview` | None | None | Shows Print Preview in place of the text | No | No difference. Each call switches between showing and hiding it. The macro goes on without waiting for the preview to close, so while it is open, `$p` and `$P` of `ExpandParameter` return page numbers. |
| `PrintPageSetup` | None | None | Shows the Page Setup dialog for printing | No | You can also use it while the preview is open. It does not open the preview. The preview is laid out again with what you set with OK. |

## Working with files, and others

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `OpenHfromtoC` | None | None | Opens the C/C++ header or source with the same name in a new window. If it is already open, its window is brought to the front. The position of the cursor is also put in the history of Tag Jump. | No | In a document without a file, in a document that is not C/C++, and when the other file does not exist, the status bar shows "There is no corresponding header (source) file". It does not beep. |
| `ActivateSQLPLUS` | None | None | Shows the panel with the output of the database | No | SAKURA Editor brings the window of the running SQL*Plus to the front. MATSU Editor has no such window, so the panel that shows the output takes its place (ADR-0023). |
| `ExecSQLPLUS` | None | None | Runs the document on the default connection of `databases.ini` and shows the output in the panel | No | SAKURA Editor pastes `@file` into the running SQL*Plus. MATSU Editor runs the command in the settings of the connection. In a document without a file, the menu item is gray. |
| `ExecDatabaseChoice` | None | None | Lets you choose a connection from a list, and runs the document on it | Yes | A function only in MATSU Editor. Your choice does not change the default connection. In a document without a file, the menu item is gray. |
| `Browse` | None | None | Opens the file with the program that the OS has set for it | No | In a document without a file, does nothing |
| `ViewMode` `ReadOnly` | None | None | Turns View Mode on or off. In View Mode, all edits are refused. | No | The two names are the same function. In View Mode, the document also cannot be saved to its own file. Each switch checks whether the file can be written, and locks the file again. |
| `PropertyFile` | None | None | Shows the properties of the file in a message box | No | No difference (the box is only for reading) |
| `ExitAllEditors` | None | None | Closes all windows and quits. For a window with unsaved changes, asks whether to save them. If you cancel, everything stops. | No | `ExitAll` of SAKURA Editor also ends the resident process. MATSU Editor has no resident process, so `ExitAllEditors` and `ExitAll` do the same. |
| `ExitAll` | None | None | Same as above | No | See the row above |
| `PutFile` | 1 file name (string), 2 encoding (number; 0, Shift_JIS, if omitted; 99 is the encoding of the document), 3 option (number; the bit 0x01 writes only the selection; 0 if omitted) | None | Writes the document or the selection to a file. The file does not become the file of the document. | No | If the file name is empty, does nothing. When it writes the selection and there is none, no text is written (only the BOM for an encoding with a BOM). The file is replaced as a whole (if writing fails, the old file stays; SAKURA Editor empties the old file and writes into it). Characters that cannot be written become `?` or a similar character. A failure is shown in a message, and the macro goes on. |
| `InsFile` | 1 file name (string), 2 encoding (number; 0, Shift_JIS, if omitted; 99 is the encoding of the document), 3 option (number; not used) | None | Reads a file and inserts it at the cursor. The line endings of the file are kept. A selection is replaced, and the inserted text is then selected. | No | If the file name is empty, does nothing. In SAKURA Editor, encoding 99 is "the encoding with which the file was last opened". MATSU Editor does not have that history yet, so it is the encoding of the document. If the file cannot be read, a message box says so, and the macro goes on. |

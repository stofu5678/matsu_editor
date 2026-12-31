<!-- ja: 9839cfff1424d4eb -->
# Key Macros

A key macro records what you do with keys and menus and plays it back later in the same order. When you save it, it becomes a text file with the extension `.mac`.

## Where to find it

The functions are in the **Tool** menu.

| Menu item | Default key | Behavior |
|---|---|---|
| Start/Stop Recording Key Macro | `Ctrl+Shift+M` | Starts recording. During a recording, ends it |
| Save Key Macro | `Ctrl+M` | Writes the recorded key macro to a file |
| Load Key Macro | `Ctrl+L` | Chooses the file to play back |
| Run Key Macro | `Ctrl+Shift+L` | Plays the key macro back |

The function names are, from top to bottom, `F_RECKEYMACRO`, `F_SAVEKEYMACRO`, `F_LOADKEYMACRO` and `F_EXECKEYMACRO`. To choose a file and run a `.mac` macro or a macro in another language, use **Run a Macro by Name...** (`F_EXECEXTMACRO`).

## How to use it

1. Choose **Start/Stop Recording Key Macro**. The recording starts
2. Do what you want to record
3. Choose **Start/Stop Recording Key Macro** again. The recording ends
4. Play the recorded operations back with **Run Key Macro**
5. To keep them, write them to a file with **Save Key Macro**

When the recording ends, what was recorded is written to `RecKey.mac` in the macro folder. The macro folder is **Macro Folder** on the **Macro** page of **Common Settings**. If that is empty, it is the folder of the settings file. If there is no settings file, nothing is written to a file, and the recording stays only in the window.

When you start the next recording, the one before it is discarded. To keep it, save it first.

If you save or load during a recording, the recording is ended first.

## What is recorded

- Characters that you type are recorded one by one as `Char(character code)`. Characters confirmed in the IME are also recorded one by one
- Editing operations are recorded: cursor movement, selection, deletion, paste, search, replace, conversion between upper and lower case and so on
- Opening, saving and closing files, printing and the like are not recorded. Most window operations are not recorded either, but `WindowTopMost`, `ActivateWinOutput` and `PreviewTab` are. Whether something is recorded is decided for each function. See the column "Recorded in key macros" in the tables of the "Macro Functions" chapters (it is the same as in the table of SAKURA Editor)
- Functions that return a value (`GetLineStr` and so on) are not recorded in a key macro
- Running another macro file is recorded as one line, `ExecExternalMacro(...)`. The playback runs that file

## Playback

- The recorded operations run one by one, in order
- Each operation is one step for undo
- If an operation fails, the playback stops there
- **Load Key Macro** only remembers the file name. The file is read when it is played back. You can also choose macro files other than `.mac`
- All windows share the name of the file to play back. It is not written to the settings file, so you have to choose the file again after a restart (`RecKey.mac` is still there)

## Format of the file

It is a text file with one operation in each line. You can write or correct it yourself.

A saved file is in UTF-8 with a BOM, and its line endings are CR LF. The first line is the comment `//キーボードマクロのファイル` ("key macro file"; it is in Japanese in every display language). At the end of each line with an operation there is a comment with the name of the function, separated by a tab.

```
//キーボードマクロのファイル
GoFileTop();	// Start of File
InsText('Memo\n');	// Paste Text
Up();	// Cursor Up
SelectLine(0);	// Select Complete Line
ToUpper();	// Upper Case
```

This example adds a line `Memo` at the start of the document and changes that line to upper case. The comments are the shown names of the functions, which are added when the macro is saved. You do not need them when you write a file by hand.

These are the rules for writing.

- Empty lines and lines that start with `//` are skipped
- The form is `Name(argument, argument, ...);`. The name is the name of a macro function. It can also have `S_` in front
- An argument is a number or a string. A number must fit in a 32-bit integer. A string is enclosed in `'` or `"`
- In a string you can use `\\` `\'` `\"` `\r` `\n` `\t` and `\uXXXX` (1 to 4 hexadecimal digits)
- It is an error if the type of an argument is not the one that the function takes. You can write up to 4 arguments (or, when the function takes more, up to that number)
- What stands after `)` is skipped (you can write `;` and a comment there)
- Of the functions that return a value, these can be written as a statement: `ChangeTabWidth`, `ChangeWrapColm` (`ChangeWrapColumn`), `ChangeInsertSpace`, `SetDrawSwitch`, `Sleep` and the message boxes (`MessageBox`, `ErrorMsg`, `WarnMsg`, `InfoMsg`, `OkCancelBox`, `YesNoBox`). The returned value is discarded
- A file without a BOM is read as Shift_JIS, even if it looks like UTF-8. When you use characters other than ASCII, save the file as UTF-8 with a BOM

The file is read at the playback. If it has an error, the line and the column (only when it is known) are shown, and the reading stops there.

## Differences from SAKURA Editor

- Typed characters are recorded as code points. SAKURA Editor records UTF-16 units, so a character of two units, such as an emoji, takes two lines in SAKURA Editor and one line in MATSU Editor. If you play back such a file with two lines from SAKURA Editor in MATSU Editor, the first `Char` fails because of a wrong argument (half of a surrogate pair is not accepted as a character on its own). The playback stops at the operation that failed
- The reading stops at the first error in the file. SAKURA Editor shows a box for each error and reads to the end
- When a recording ends and the macro folder is empty, `RecKey.mac` is written to the folder of the settings file. SAKURA Editor writes it to the current folder in that case
- What can be recorded and the format of the file follow SAKURA Editor

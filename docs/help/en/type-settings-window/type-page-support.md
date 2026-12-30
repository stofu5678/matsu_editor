<!-- ja: 2c7e2b1276f57c3c -->
# File Type Settings: Support

On this page you set the input completion, the external help, the warning when saving, the details of the indent for C/C++, and the detection of the indent when a file is opened. The keys are in `[Types(N)]` of `matsu.ini`.

## Input Completion

Here you choose where the candidates of the input completion come from. How to use it is explained in "Input Completion" of the chapter "Commands: Tool".

| Item | Key | Behavior |
|---|---|---|
| Lexicon File | `szHokanFile` | A file with the words for the candidates, one word on each line. Choose it with **...** on the right |
| Kind of input completion | `nHokanType` | Choose **None** (0) or a plugin that completes |
| Case Insensitive | `bHokanLoHiCase` | Uppercase and lowercase are not distinguished when candidates are searched |
| Candidates: In current file | `bUseHokanByFile` | The words of the open document are candidates |
| Candidates: From Keyword Set | `bUseHokanByKeyword` | The highlighted keywords of this type are candidates |

- In the list **Kind of input completion**, the plugins that add a completion follow **None**. When such a plugin can no longer be used, the value in the file stays as it is, and "(unusable plugin N)" is shown. SAKURA Editor shows **None** and writes 0 with **OK**.

## External help settings

| Item | Key | Behavior |
|---|---|---|
| External Help Settings | `szExtHelp` | External help file of this type (`*.hlp`, `*.chm`, `*.col`). When it is empty, the one in Common Settings is used |
| External HTML Help Settings | `szExtHtmlHelp` | External HTML help file of this type (`*.chm`, `*.col`). When it is empty, the one in Common Settings is used |
| Don't open multiple viewers | `bTypeHtmlHelpIsSingle` | Only one viewer of the HTML help is started |

When a file is set here, the functions **External Help 1** and **External HTML Help** (`F_EXTHELP1`, `F_EXTHTMLHELP`) use the one of this type before the one in Common Settings.

## Warning when saving

| Item | Key | Behavior |
|---|---|---|
| Warn about mixed line endings when saving | `bChkEnterAtEnd` | When a document has different kinds of line endings and they are not converted when it is saved, you are asked whether to change them all to the current line ending. When off, you are not asked. `FileSaveAs` in a macro saves without asking, whatever this setting is |

## C/C++ Indent Settings

This is how the smart indent works when it is set to **C/C++** on the **Screen** page.

| Item | Key | Behavior |
|---|---|---|
| Ignore strings | `bIndentCppStringIgnore` | Symbols inside strings and character constants are not used to decide the indent |
| Ignore comments | `bIndentCppCommentIgnore` | Symbols inside comments are not used to decide the indent |
| Undo separately from typing | `bIndentCppUndoSep` | What the smart indent changed is a separate step of undo |

## Detection of the indentation style

| Item | Key | Behavior |
|---|---|---|
| Detect an indentation style when a file is loaded | `bDetectIndentationStyleOnFileLoad` | When a file is opened, it is examined whether its indent is tabs or spaces and how wide it is, and the result is applied only to that document |

The rules of the detection are as follows.

1. The first 256 lines of the file are examined. Only the beginning of each line is looked at.
2. When an `.editorconfig` that applies to the file has `indent_style`, it takes priority over examining the characters.
3. Otherwise, the characters at the start of the lines decide. When more than 4 times as many lines start with a tab as with a space, the indent is tabs. When more than 4 times as many lines start with a space as with a tab, it is spaces. When the difference is small, nothing is decided.
4. When the indent is spaces, the difference between the indent of each line and that of the line before is counted, and the most frequent difference is the width.
5. The result applies only to **TAB Width** and **Insert SPACE** of that document. The settings of the type are not changed.

- A width that is not between 1 and 64 is not used.
- For a large file that is still being read, the detection is done at the end of the reading.

## Differences from SAKURA Editor

- In the detection, the form `[*.ext]` of `.editorconfig` applies only to files with exactly that extension. SAKURA Editor compares only the beginning, so `[*.cpp]` also applies to `.c` files. MATSU Editor fixes this as a bug of SAKURA Editor.
- The detection reads only a range at the beginning of each line for the characters there. The time does not change with long lines or large files.
- A value of `.editorconfig` above the upper limit of the width (64) is not taken. SAKURA Editor passes any number to the layout as it is.

<!-- ja: 22ddf6427852b280 -->
# File Type Settings...

Opens the dialog that changes the settings of each type of document. A type is a kind of file, such as "Default", "C/C++" or "HTML". The colors, the wrapping, the tab width, the encoding of new documents and more can be set for each type.

| Item | Description |
|---|---|
| Menu | Options > File Type Settings... |
| Function name | `F_OPTION_TYPE` |
| Default key | `Ctrl+5` |
| Macro | `OptionType` |
| Recorded in key macros | No |

The settings of the type of the current document open. To open the settings of another type, use **Settings** in the [File Type List](type-list.md).

## Dialog

The dialog has the following six pages, in this order.

| Page | What you set there |
|---|---|
| [Screen](type-page-screen.md) | Name and extensions, wrapping, tab width, indent, outline analysis, font, line breaking rules |
| [Color](type-page-color.md) | Colors and text decoration, choice of the keyword sets, how comments and strings are written, vertical lines |
| [Window](type-page-window.md) | Encoding and line ending of new documents, IME, line numbers, background image |
| [Support](type-page-support.md) | Input completion, external help, warning when saving, detection of the indent |
| [Regex Keyword](type-page-regex.md) | List of the words that are colored with a regex |
| [Keyword Help](type-page-keyhelp.md) | List of the dictionaries to look up the meaning of keywords |

- The dialog opens at the page you used last. The first time, it is **Screen**.
- **OK** saves the settings and applies them to all the windows at once. When nothing was changed, nothing is written. With **Cancel** and `Esc`, nothing changes.
- Only one dialog can be open at a time. When you use the command again while it is open, that dialog comes to the front. When you open the settings of another type, the open dialog is closed (without saving anything) and the one you asked for opens.
- The dialog is a window separate from the window of the text. You can use the window of the text while the dialog is open.

## Functions that open a page directly

The following functions, which are not in the menus, open the file type settings at a certain page. They are for the type of the current document.

| Function name | Page that opens |
|---|---|
| `F_TYPE_SCREEN` | Screen |
| `F_TYPE_COLOR` | Color |
| `F_TYPE_WINDOW` | Window |
| `F_TYPE_HELPER` | Support |
| `F_TYPE_REGEX_KEYWORD` | Regex Keyword |
| `F_TYPE_KEYHELP` | Keyword Help |

## How the type of a document is chosen

- When a file is opened, the list of the types is searched from the beginning (Default), and the first type whose field of extensions matches the file name is used. When none matches, the type is "Default". "Text" comes before the other types, so `.log` becomes "Text" even though TeX has it too.
- The entries in the field of extensions are separated with spaces, `;` or `,`. An entry without wildcards (`txt`, `Makefile`) matches the whole file name or the part after the last `.`. An entry with `*` or `?` (`*.txt`) is matched against the whole file name. Uppercase and lowercase are not distinguished.
- When the file name changes with **Save As**, the type is chosen again from the new name. However, a type that you chose with **Temp Apply** in the [File Type List](type-list.md) or with `ChangeType` in a macro is not chosen again (until a file is read the next time).

## Built-in types

The following 17 types, the same as in SAKURA Editor, are there from the start in this order. Their numbers and contents are the same as in SAKURA Editor.

Default, Text, C/C++, HTML, PL/SQL, COBOL, Java, Assembler, AWK, MS-DOS batch file, Pascal, TeX, Perl, Python, Visual Basic, Rich text, Ini file

MATSU Editor adds the following types, which SAKURA Editor does not have. They get the numbers from 17 on that the settings file does not use for types of your own, in this order (when there is not enough room, some types are left out).

JavaScript, TypeScript, JSON, CSS, Markdown, Rust, Go, Ruby, Shell script, YAML, SQL, MySQL, PostgreSQL, SQL Server, SQLite, BigQuery

The type Python also has the built-in functions (`print` and so on) as its second keyword set.

## Where the settings are in the settings file

The settings of a type are saved in `[Types(N)]` of [the settings file matsu.ini](../intro/settings-file.md), with the same key names as in SAKURA Editor. `N` is the number in the list of the types (0 is Default). The number of types is `nTypesCount` in `[Other]`. The keys of each page are in the tables of that page.

The following numbers are together in one key, `nInts`, in this order.

`nInts` = number, wrap width, letter spacing, TAB width, keyword highlight 1, keyword highlight 2, string escape, unit of the line numbers, line number delimiter, ASCII word wrap, number of the print settings, TSV mode

When you save with **OK**, the settings file is rewritten under an exclusive lock. The other sections, and what other windows change at the same time, are not lost.

## Parts that cannot be used

The parts for functions that MATSU Editor does not use are gray. They show the value of the file but do not change it. This dialog has only three gray parts of this kind, all on the **Window** page (the two for the IME and the document icon, when the OS is not Windows).

## Differences from SAKURA Editor

- The settings are saved in `matsu.ini`, not in `sakura.ini` of SAKURA Editor.
- The dialog is not modal, because GPUI has no modal child windows.
- As in SAKURA Editor, the pages of the dialog list the items of the plugins that MATSU Editor uses (smart indent, outline analysis, input completion). When a plugin can no longer be used, the value in the settings file is not changed, and "(unusable plugin N)" is shown. SAKURA Editor shows the first item of the list and writes 0 with **OK**.

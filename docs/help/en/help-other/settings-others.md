<!-- ja: 9e0613f09dbb1864 -->
<!-- not a name: 段数 -->
# Settings Functions That Are Not in the Menus

These are the functions for modes and settings that are not in the menus: the input line ending (NEL, LS, PS), the font size, and the functions that open File Type Settings.

| Function name | Shown name | Key | Macro |
|---|---|---|---|
| `F_CHGMOD_EOL_NEL` | Input Line Ending (NEL) | None | `ChgmodEOL(5)` |
| `F_CHGMOD_EOL_LS` | Input Line Ending (LS) | None | `ChgmodEOL(6)` |
| `F_CHGMOD_EOL_PS` | Input Line Ending (PS) | None | `ChgmodEOL(7)` |
| `F_SETFONTSIZE` | Font Size Settings | None | `SetFontSize(size, steps, method)` |
| `F_SETFONTSIZEUP` | Increase Font Size | `Ctrl+Wheel-Up` | None |
| `F_SETFONTSIZEDOWN` | Decrease Font Size | `Ctrl+Wheel-Down` | None |
| `F_TYPE_SCREEN` | (no name) | None | None |
| `F_TYPE_COLOR` | (no name) | None | None |
| `F_TYPE_WINDOW` | (no name) | None | None |
| `F_TYPE_HELPER` | (no name) | None | None |
| `F_TYPE_REGEX_KEYWORD` | (no name) | None | None |
| `F_TYPE_KEYHELP` | (no name) | None | None |

## Input line ending (NEL, LS, PS)

Makes the line break that Enter inserts NEL, LS or PS. It is a setting of each document. The text does not change, and the document does not become modified.

- The menu that you get with a right-click on the line ending in the status bar has **Input Line Ending (NEL)**, **Input Line Ending (LS)** and **Input Line Ending (PS)**. They are there only when **Enable the line endings NEL, PS and LS** (`bEnableExtEol` in `matsu.ini`) on the **Editing** page of **Common Settings** is on (off by default).
- The functions that set CRLF, LF or CR are in the menu. They are on the page about modes in the chapter about Common Settings.

## Font size

- `F_SETFONTSIZE` (macro `SetFontSize(size, steps, method)`, recorded in key macros):
  - "size" is a number in tenths of a point (120 for 12 points). It is kept between 1 point and 72 points. When it is 0, "steps" is used.
  - "steps" moves by this number in the zoom table (positive enlarges, negative reduces), counted from the current font size. The table has 72 steps, and the results are multiples of 0.5 points. When both "size" and "steps" are 0, nothing changes.
  - "method" is what is changed.

    | method | What changes |
    |---|---|
    | 0 | The common font (written to `matsu.ini`; the size does not change in windows whose type uses its own font) |
    | 1 | The font of the document type (the type then has its own font; written to `matsu.ini`) |
    | 2 | Only this window (temporary) |

    With any other number, nothing changes.
  - Only TrueType fonts change.
- `F_SETFONTSIZEUP` `F_SETFONTSIZEDOWN`: the same as moving 1 step forward (back) in the table with method 2. Only the size in this window changes. Turn the wheel while holding down `Ctrl` to run them.
  - When you change the font in **Common Settings** or **File Type Settings**, the size of only this window stays only when both the font size of the settings and whether the type uses its own font are the same as before. When one of them changes, the size goes back to the font size of the settings (also when you turn the type's own font on or off at the same size).

## Opening File Type Settings (at a page)

The 6 functions open **File Type Settings** for the type of the current document at these pages.

| Function name | Page that opens |
|---|---|
| `F_TYPE_SCREEN` | Screen |
| `F_TYPE_COLOR` | Color |
| `F_TYPE_WINDOW` | Window |
| `F_TYPE_HELPER` | Support |
| `F_TYPE_REGEX_KEYWORD` | Regex Keyword |
| `F_TYPE_KEYHELP` | Keyword Help |

- In SAKURA Editor, these functions do nothing. They are used only for the numbers of the help pages. In MATSU Editor, they open the page directly (the same idea as `F_OPTION_GENERAL` and the others, which open a page of **Common Settings** directly).
- They are not in the menus, the default keys or the macro names.
- For what is on the pages, see the chapter "Commands: Options (File Type Settings) and Window".

## Functions in other chapters

Of the functions that are not in the menus, these are explained in other chapters.

| Function name | Chapter with the explanation |
|---|---|
| `F_OPTION_GENERAL` to `F_OPTION_MAINMENU` (the functions that open a page of Common Settings directly) | The page "Common Settings" of "Commands: Options (Common Settings)" |
| `F_EXECMD` | The page about Run External Command in "Commands: Tool" |
| `F_ONELINER_0` to `F_ONELINER_49` | The page about One-liner in "Features Only in MATSU Editor" |
| `F_AI_PROMPT_0` to `F_AI_PROMPT_49` | The page about sending to generative AI in "Features Only in MATSU Editor" |
| `F_AI_PROMPT_LIST`, `F_AI_ASK`, `F_AI_SETTINGS`, `F_AI_LOG_SHOW` | [The menu](../matsu-only/ai-send.md#menu) on the page about sending to generative AI in "Features Only in MATSU Editor" (`F_AI_SETTINGS` opens Common Settings) |
| `F_CUSTMENU_1` to `F_CUSTMENU_24`, `F_MENU_RBUTTON` | The page about the custom menu in "Commands: Tool" |

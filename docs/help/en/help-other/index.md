<!-- ja: 83c95c94451afde9 -->
# Commands: Help, and Commands That Are Not in the Menus

This chapter has two kinds of functions.

1. The functions of the **Help** menu (one page for each function)
2. The functions that are in no menu (explained in tables, by kind)

You run a function that is not in the menus from a key, the toolbar, the custom menu, the **Command List** or a macro. To assign it to a key, use the **Key Assignment** page of **Common Settings**. How to use the **Command List** is on the page [Command List](command-list.md).

## The Help menu

| Function name | Menu | Default key | Page |
|---|---|---|---|
| `F_HELP_CONTENTS` | Open Help Contents | `Alt+F1` | [Open Help Contents](help-contents.md) |
| `F_HELP_SEARCH` | Search Help by Keyword | `Alt+Shift+F1` | [Search Help by Keyword](help-search.md) |
| `F_MENU_ALLFUNC` | Command List | `Shift+F1` | [Command List](command-list.md) |
| `F_CREATEKEYBINDLIST` | Copy Key Assignment List | `Ctrl+Q` | [Copy Key Assignment List](copy-key-bind-list.md) |
| `F_EXTHELP1` | External Help 1 | `Ctrl+F1` | [External Help 1](ext-help1.md) |
| `F_EXTHTMLHELP` | External HTML Help | `F1` | [External HTML Help](ext-html-help.md) |
| `F_ABOUT` | About MATSU Editor | `Ctrl+Shift+F1` | [About MATSU Editor](about.md) |

`F1` alone does not open the help of MATSU Editor. As in SAKURA Editor, `F1` is External HTML Help. The help of MATSU Editor is `Alt+F1`. On macOS, `Alt` is `Option`.

## Functions that are not in the menus

The functions that are not in the menus and are not explained in another chapter are on these pages, by kind.

| Kind (group in the command list) | Functions | Page |
|---|---|---|
| File related | `F_FILESAVE_QUIET`, `F_OPEN_FOLDER_IN_EXPLORER`, the 4 that open a shell, `F_PROFILEMGR` | [File Location and Shell, Saving, Profiles](file-shell.md) |
| Cursor related | `F_UP` `F_DOWN` `F_LEFT` `F_RIGHT`, half pages, current line to the top or bottom, scrolling by 1 line, Auto Scroll, the 8 of the wheel | [Basic Cursor Movement and Scrolling](cursor-scroll.md) |
| Selection related, Box Selection related, Mode change related | The 12 movements with "(Sel.)" and "(Box Sel.)", `F_SELECTLINE`, `F_CANCEL_MODE` | [Selecting, Moving Box Selections, Selecting a Line, Canceling Modes](select-box-keys.md) |
| Typing, Insert related, Clipboard related | `F_WCHAR`, `F_IME_CHAR`, `F_INSTEXT_W`, `F_ADDTAIL_W`, `F_COPYDIRPATH` | [Typing Characters, Inserting Text, Copying the Folder Name](input.md) |
| Search related | `F_REPLACE`, `F_REPLACE_ALL`, `F_SEARCH_BOX` | [Running a Replace, the Search Box, and Other Search Functions](search-others.md) |
| Mode change related, Settings related | `F_CHGMOD_EOL_NEL` `F_CHGMOD_EOL_LS` `F_CHGMOD_EOL_PS`, the 3 of the font size, the 6 of `F_TYPE_*` | [Settings Functions That Are Not in the Menus](settings-others.md) |

MATSU Editor has a command for every function that is not in the menus.

## Functions that are not in the menus and are in other chapters

These functions are not in the menus either. They are explained in other chapters.

| Function name | Chapter with the explanation |
|---|---|
| `F_FILESAVEAS`, `F_FILEOPEN_DROPDOWN` | "Commands: File" |
| `F_CTRL_CODE` | "Commands: Edit" |
| `F_GREP`, `F_GREP_REPLACE`, `F_JUMP`, `F_OUTLINE_TOGGLE`, `F_TAGJUMP_LIST`, `F_TAGJUMP_CLOSE`, `F_BOOKMARK_PATTERN`, `F_DIFF` | "Commands: Search" (the list is on [Running a Replace, the Search Box, and Other Search Functions](search-others.md)) |
| `F_OPTION_*`, such as `F_OPTION_GENERAL` | The page "Common Settings" of "Commands: Options (Common Settings)" |
| `F_EXECMD`, `F_CUSTMENU_1` to `F_CUSTMENU_24`, `F_MENU_RBUTTON` | "Commands: Tool" |
| `F_ONELINER_0` to `F_ONELINER_49`, `F_AI_PROMPT_0` to `F_AI_PROMPT_49` | "Features Only in MATSU Editor" |

## Functions that only macros call

The functions that only macros can call and that cannot be put into a menu or assigned to a key (23 functions, such as `F_FILEOPEN2`, `F_PUTFILE`, `F_MOVECURSOR` and `F_TRACEOUT`) are in the "Macro Functions" chapters. The names of the macros are the same as in SAKURA Editor.

`F_ISEARCH_ADD_CHAR`, `F_ISEARCH_ADD_STR` and `F_ISEARCH_DEL_BACK`, which are used inside Incremental Search, are internal functions for what you type during the search. They are not in the menus, the keys or the macros.

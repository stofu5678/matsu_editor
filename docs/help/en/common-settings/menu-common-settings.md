<!-- ja: 094063ea24dd0210 -->
# Common Settings

Changes the settings that all windows share, in one dialog.

- Function name: `F_OPTION`
- Menu: Options → Common Settings...
- Default key: `Ctrl+6`
- Macro: `OptionCommon()` (no arguments; not recorded in key macros)

## How to use the dialog

- The dialog opens at the page that you used last. The first time it is **General**
- The list of the pages is at [the start of this chapter](index.md#pages-of-the-common-settings-dialog). Press the name of a page to move to that page
- `Tab` moves between the parts of the page. `Ctrl+Tab` or `Ctrl+PageDown` moves to the next page, and `Ctrl+Shift+Tab` or `Ctrl+PageUp` to the previous page
- A mark such as `(F)` after the name of a part is its access key, which you press together with `Alt`
- The number fields that have ▲▼ buttons in SAKURA Editor have ▲▼ on their right here too. Press them, or press `↑` `↓` in the field, to raise or lower the number by 1. The number stops at the ends of its range. While you hold ▲▼ down, the number starts to move after 0.5 seconds and then moves every 0.1 seconds: by 5 after 2 seconds, and by 20 after 5 seconds (`↑` `↓` in the field follow the key repeat of the OS and always move by 1). The access key of the name of a group of choices does not change the choice: it moves the focus to the button that is chosen in the group. The access key of a list box (**Colors(L)** in **File Type Settings**) does not change the selection either, and moves the focus to the list
- `Enter` is **OK**, and `Esc` is **Cancel**
- When you press **OK**, the settings of all pages are written to `matsu.ini`, and all open windows start to use the new settings at once
- **Cancel** writes nothing
- There is one exception: **Clear History** on the **General** page deletes the history right after you confirm, and writes this to the file. **Cancel** does not bring it back

## Parts that are not available

The parts of settings that MATSU Editor does not use are shown in gray, with "(not available)" after their names. They show the value of the file but do not rewrite it. The value in the file stays as it is.

## Functions that open a page directly

Each page has a function that opens it. The functions that begin with `F_OPTION_` are not in the menus. `F_ONELINER_SETTINGS` and `F_AI_SETTINGS` are in the submenus **One-liner** and **Generative AI** of **Tool**.

| Function name | Page that opens |
|---|---|
| `F_OPTION_GENERAL` | General |
| `F_OPTION_WINDOW` | Window |
| `F_OPTION_MAINMENU` | Main Menu |
| `F_OPTION_TOOLBAR` | Toolbar |
| `F_OPTION_TAB` | Tab Bar |
| `F_OPTION_STATUSBAR` | Status Bar |
| `F_OPTION_EDIT` | Editing |
| `F_OPTION_FILE` | File |
| `F_OPTION_FNAME` | File Name Display |
| `F_OPTION_BACKUP` | Backup |
| `F_OPTION_FORMAT` | Format |
| `F_OPTION_GREP` | Search |
| `F_OPTION_KEYBIND` | Key Assignment |
| `F_OPTION_CUSTMENU` | Custom Menu |
| `F_OPTION_KEYWORD` | Keyword Highlight |
| `F_OPTION_HELPER` | Support |
| `F_OPTION_MACRO` | Macro |
| `F_OPTION_PLUGIN` | Plugin |
| `F_ONELINER_SETTINGS` (only in MATSU Editor) | One-liner |
| `F_AI_SETTINGS` (only in MATSU Editor) | Generative AI |

No function opens the **Shell** page directly.

## Differences from SAKURA Editor

- The pages and their order are those of the common settings of SAKURA Editor, with **Shell**, **One-liner** and **Generative AI** added
- The dialog is a window of MATSU Editor, not a standard property sheet of the OS. Its buttons are OK and Cancel
- When OK writes the settings, the other parts of the file and the changes that other windows wrote are not lost. The file is locked while it is written
- Showing the parts that are not used in gray is a rule of MATSU Editor

<!-- ja: 21688135732f88eb -->
# Commands: Options (Common Settings)

This chapter describes the functions of the **Options** menu and each page of the **Common Settings** dialog.

**File Type List** and **File Type Settings**, which are also in the **Options** menu, are in the chapter "Commands: Options (File Type Settings) and Window".

## Functions of the Options menu

| Menu item | Function name | Default key | Page |
|---|---|---|---|
| Hide/Show Toolbar | `F_SHOWTOOLBAR` | `Ctrl+1` | [Showing and Hiding Bars](menu-bars.md) |
| Hide/Show Function Keys | `F_SHOWFUNCKEY` | `Ctrl+2` | [Showing and Hiding Bars](menu-bars.md) |
| Hide/Show Tab Bar | `F_SHOWTAB` | None | [Showing and Hiding Bars](menu-bars.md) |
| Hide/Show Status Bar | `F_SHOWSTATUSBAR` | `Ctrl+3` | [Showing and Hiding Bars](menu-bars.md) |
| Hide/Show Minimap | `F_SHOWMINIMAP` | None | [Showing and Hiding Bars](menu-bars.md) |
| Common Settings... | `F_OPTION` | `Ctrl+6` | [Common Settings](menu-common-settings.md) |
| Font Settings... | `F_FONT` | `Ctrl+7` | [Font Settings](menu-font.md) |
| Manage History... | `F_FAVORITE` | None | [Manage History](menu-history.md) |
| Line Wrap Method (Don't Wrap, Wrap at Set Column, Wrap at Window Edge) | `F_TMPWRAPNOWRAP` `F_TMPWRAPSETTING` `F_TMPWRAPWINDOW` | `Ctrl+Alt+X` `Ctrl+Alt+S` `Ctrl+Alt+W` | [Switching the Wrap Mode](menu-wrap.md) |
| Wrap Width | `F_WRAPWINDOWWIDTH` | `Ctrl+Alt+U` | [Switching the Wrap Mode](menu-wrap.md) |
| Character Count Method | `F_SELECT_COUNT_MODE` | None | [Character Count Method](menu-count-mode.md) |
| Insert/Overwrite Mode Toggle | `F_CHGMOD_INS` | `Insert` | [Modes, Encoding and Line Ending](menu-modes.md) |
| View Mode | `F_VIEWMODE` | None | [Modes, Encoding and Line Ending](menu-modes.md) |
| Auto-display Keyword Help | `F_TOGGLE_KEY_SEARCH` | None | [Modes, Encoding and Line Ending](menu-modes.md) |
| Select Encoding... | `F_CHG_CHARSET` | None | [Modes, Encoding and Line Ending](menu-modes.md) |
| Input Line Ending (CRLF, LF, CR) | `F_CHGMOD_EOL_CRLF` `F_CHGMOD_EOL_LF` `F_CHGMOD_EOL_CR` | None | [Modes, Encoding and Line Ending](menu-modes.md) |
| File Type List..., File Type Settings... | `F_TYPE_LIST` `F_OPTION_TYPE` | `Ctrl+4` `Ctrl+5` | The chapter "Commands: Options (File Type Settings) and Window" |

"Default key" is the default assignment that is compatible with SAKURA Editor (`key_bindings.rs`). On macOS, the assignments of MATSU Editor for macOS are laid over it. You can change the keys on the **Key Assignment** page.

## Pages of the Common Settings dialog

The pages of the dialog are in this order.

| Page | What it sets |
|---|---|
| [General](page-general.md) | Cursor, scrolling, number of history entries, confirmation when closing |
| [Window](page-window.md) | Display of the bars, ruler, format of the title bar, split window |
| [Main Menu](page-main-menu.md) | Structure of the menu bar |
| [Toolbar](page-toolbar.md) | Buttons of the toolbar |
| [Tab Bar](page-tab.md) | Display and behavior of the tab bar |
| [Status Bar](page-status-bar.md) | Display of the character code and the column |
| [Editing](page-edit.md) | Copy and paste, overwrite mode, drag and drop |
| [File](page-file.md) | Exclusive control, saving, opening files |
| [File Name Display](page-file-name.md) | Shortening and replacing paths |
| [Backup](page-backup.md) | Backup when saving |
| [Format](page-format.md) | Format of the date and time, heading marks, quotation character |
| [Search](page-search.md) | Search, Grep, Tag Jump |
| [Key Assignment](page-keys.md) | Which key runs which function |
| [Custom Menu](page-custom-menu.md) | 25 menus, such as the right-click menu |
| [Keyword Highlight](page-keyword.md) | Sets of highlighted keywords |
| [Support](page-support.md) | Keys that accept a completion, external help, keyword help |
| [Macro](page-macro.md) | Registered macros and running them automatically |
| [Plugin](page-plugin.md) | Enabling plugins, and the list of plugins |
| [Shell](page-shell.md) | Settings of the shell tabs (only in MATSU Editor) |
| [One-liner](page-oneliner.md) | Registered one-liners (only in MATSU Editor) |
| [Generative AI](page-ai.md) | Destinations for sending to generative AI (only in MATSU Editor) |

SAKURA Editor does not have the pages **Shell**, **One-liner** and **Generative AI**.

## How to read the pages

Every page lists its settings in tables.

- "Key" is the name in the `[Common]` section of `matsu.ini`. When it is another section, its name is written above the table. The names are the same as in `sakura.ini` of SAKURA Editor. For `matsu.ini`, see "The Settings File matsu.ini" in the chapter "Introduction"
- "Default" is the value when the key is not in the settings file
- Items marked "Not available" are on the screen, but MATSU Editor does not use them. They are shown in gray and their values are not rewritten. The value in the file stays as it is

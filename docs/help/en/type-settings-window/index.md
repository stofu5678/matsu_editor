<!-- ja: e5081f838cb65411 -->
# Commands: Options (File Type Settings) and Window

This chapter explains two things.

- **File Type List...** and **File Type Settings...** of the **Options** menu, and the six pages of the dialog of the file type settings
- The functions of the **Window** menu

The other functions of the **Options** menu (the common settings, the font, showing the bars and so on) are in the chapter "Commands: Options (Common Settings)".

## File type settings

A type is a set of settings for one kind of file. It is chosen automatically from the file name. The colors, the wrapping, the tab width, the encoding of new documents and more can be different for each type.

| Page | Description |
|---|---|
| [File Type List...](type-list.md) | The list of the types. Apply a type temporarily, add, duplicate, delete, reorder, initialize, import and export types |
| [File Type Settings...](type-settings.md) | Opens the settings of the type of the current document. How the dialog is made up, and how the type is chosen |
| [Screen](type-page-screen.md) | Name and extensions, wrapping, tab width, indent, outline analysis, font, line breaking rules |
| [Color](type-page-color.md) | Colors, choice of the keyword sets, how comments and strings are written, vertical lines |
| [Window](type-page-window.md) | Encoding and line ending of new documents, IME, line numbers, background image |
| [Support](type-page-support.md) | Input completion, external help, warning when saving, detection of the indent |
| [Regex Keyword](type-page-regex.md) | Rules that color text with a regex |
| [Keyword Help](type-page-keyhelp.md) | Dictionaries to look up the meaning of words |

## Window menu

These are the functions of the **Window** menu, in the order of the menu.

### Split

| Menu item | Function name | Default key | Page |
|---|---|---|---|
| Toggle Horizontal Split | `F_SPLIT_V` | `F4` | [Toggle Horizontal Split](split-v.md) |
| Toggle Vertical Split | `F_SPLIT_H` | `Shift+F4` | [Toggle Vertical Split](split-h.md) |
| Toggle 4-way Split | `F_SPLIT_VH` | `Ctrl+Shift+;` | [Toggle 4-way Split](split-vh.md) |

### Close

| Menu item | Function name | Default key | Page |
|---|---|---|---|
| Close | `F_WINCLOSE` | `Alt+F4` | "Close" in the chapter "Commands: File" |
| Close All | `F_WIN_CLOSEALL` | None | [Close All](win-closeall.md) |
| Close All Other Windows or Tabs | `F_TAB_CLOSEOTHER` | None | [Close All Other Windows or Tabs](tab-closeother.md) |

### Move between windows

| Menu item | Function name | Default key | Page |
|---|---|---|---|
| Next Window | `F_NEXTWINDOW` | `Ctrl+Tab` | [Next Window](nextwindow.md) |
| Prev Window | `F_PREVWINDOW` | `Ctrl+Shift+Tab` | [Prev Window](prevwindow.md) |
| Window List... | `F_WINLIST` | None | [Window List...](winlist.md) |
| Window List (Dialog)... | `F_DLGWINLIST` | None | [Window List (Dialog)...](dlgwinlist.md) |

### Arrange

| Menu item | Function name | Default key | Page |
|---|---|---|---|
| Cascade | `F_CASCADE` | `Ctrl+Alt+E` | [Cascade](cascade.md) |
| Tile Horizontally | `F_TILE_V` | `Ctrl+Alt+H` | [Tile Horizontally](tile-v.md) |
| Tile Vertically | `F_TILE_H` | `Ctrl+Alt+T` | [Tile Vertically](tile-h.md) |
| Always on Top | `F_TOPMOST` | None | [Always on Top](topmost.md) |
| Maximize Vertically | `F_MAXIMIZE_V` | `Ctrl+Alt+Shift+↑` | [Maximize Vertically](maximize-v.md) |
| Maximize Horizontally | `F_MAXIMIZE_H` | `Ctrl+Alt+Shift+→` | [Maximize Horizontally](maximize-h.md) |
| Minimize All | `F_MINIMIZE_ALL` | `Ctrl+Alt+Shift+↓` | [Minimize All](minimize-all.md) |

### Tab Control

This is the submenu **Tab Control**.

| Menu item | Function name | Page |
|---|---|---|
| Group Windows | `F_BIND_WINDOW` | [Group Windows](bind-window.md) |
| Close Group | `F_GROUPCLOSE` | "Close Group" in the chapter "Commands: File" |
| Close All Tabs to the Left | `F_TAB_CLOSELEFT` | [Close All Tabs to the Left](tab-closeleft.md) |
| Close All Tabs to the Right | `F_TAB_CLOSERIGHT` | [Close All Tabs to the Right](tab-closeright.md) |
| Next Group | `F_NEXTGROUP` | [Next Group](nextgroup.md) |
| Prev Group | `F_PREVGROUP` | [Prev Group](prevgroup.md) |
| Move Tab Right | `F_TAB_MOVERIGHT` | [Move Tab Right](tab-moveright.md) |
| Move Tab Left | `F_TAB_MOVELEFT` | [Move Tab Left](tab-moveleft.md) |
| New Tab Group | `F_TAB_SEPARATE` | [New Tab Group](tab-separate.md) |
| Move to Next Group | `F_TAB_JOINTNEXT` | [Move to Next Group](tab-jointnext.md) |
| Move to Prev Group | `F_TAB_JOINTPREV` | [Move to Prev Group](tab-jointprev.md) |

These functions have no default key.

### Display

| Menu item | Function name | Default key | Page |
|---|---|---|---|
| Redraw | `F_REDRAW` | `F5` | [Redraw](redraw.md) |
| Show Output Window | `F_WIN_OUTPUT` | None | [Show Output Window](win-output.md) |
| Open Preview in Another Tab | `F_PREVIEW_TAB` | None | "Preview" in the chapter "Features Only in MATSU Editor" (a function of MATSU Editor's own) |
| Open Shell Tab | `F_SHELL_TAB` | None | "Shell" in the chapter "Features Only in MATSU Editor" (a function of MATSU Editor's own) |

### List of the windows

The submenu **Window List** at the end of the menu has the names of the open documents (`F_WINDOW_LIST`), as in SAKURA Editor. The current one has a check mark, and the one you choose comes to the front. When there is nothing to list, the submenu has only a gray **(None)**. You can also see the list of the windows with **Window List...** and **Window List (Dialog)...**.

## Tab mode and groups

Some functions of the **Window** menu behave differently depending on whether you use tabs.

- When the tab bar is shown and **Group windows into a tab group** is on, both on the **Tab Bar** page of Common Settings, this is called **tab mode**. In tab mode, one window has several documents as tabs.
- In SAKURA Editor, a "group" is a set of windows that are together in one frame. In MATSU Editor, one window corresponds to one group (ADR-0015).
- When tab mode is off, each document opens in a window of its own, and all the windows are one group.
- When you turn tab mode on (by showing the tab bar, or by grouping with **Group Windows**), the documents of all the windows are gathered as tabs in the current window. When you turn tab mode off, every tab gets a window of its own.

How to use the tab bar and the tabs themselves is in the chapter "Basics".

## About the key assignments

The "Default key" of this chapter is the default assignment that is compatible with SAKURA Editor. On macOS, the assignments of MATSU Editor for macOS are added on top. You can change them on the **Key Assignment** page of **Common Settings**.

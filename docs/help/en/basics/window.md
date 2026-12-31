<!-- ja: 5f2cdb508e3e2254 -->
# Parts of the Window

A window of MATSU Editor has the following parts, from top to bottom. For the parts that you can show or hide, the table also gives the default and how to switch them.

| Order | Part | Default | How to switch |
|---|---|---|---|
| 1 | Menu bar | Shown | Cannot be hidden |
| 2 | Toolbar | Shown | `Ctrl+1` (function `F_SHOWTOOLBAR`) |
| 3 | Function key bar (when placed at the top) | Hidden | `Ctrl+2` (function `F_SHOWFUNCKEY`) |
| 4 | Tab bar (when placed at the top) | Hidden | Function `F_SHOWTAB` (no key) |
| 5 | Text area (including the minimap and the outline pane) | Shown | - |
| 6 | Tab bar (when placed at the bottom) | - | **Tab Bar** page of the common settings |
| 7 | Function key bar (when placed at the bottom) | - | **Window** page of the common settings |
| 8 | Status bar | Shown | `Ctrl+3` (function `F_SHOWSTATUSBAR`) |

The functions that switch the parts are at the top of the **Options** menu. The one for the minimap (function `F_SHOWMINIMAP`) is there too. Whether a part is shown is saved in `[Common]` of the settings file.

## Menu bar

It has eight menus: **File**, **Edit**, **Convert**, **Search**, **Tool**, **Options**, **Window** and **Help**.

- On Windows and Linux, the menu bar is inside the window. On macOS, the menus are in the macOS menu bar at the top of the screen.
- On Windows and Linux, hold down `Alt` and press the letter in parentheses after the name of a menu (for example, `F` for "File(F)") to open that menu. You can also press and release `Alt` alone to move to the menu bar. If a function is assigned to the combination of `Alt` and the letter, that function runs instead.
- In an open menu, press the character in parentheses after an item to run it. If several items have the same character, each press moves the selection to the next of them.
- You can change the contents of the menus on the **Main Menu** page of the common settings.

## Toolbar

Its buttons call functions. You can change which buttons it has and their order on the **Toolbar** page of the common settings.

- When you rest the pointer on a button, the name of its function and the keys assigned to it appear.
- A button whose function is not implemented yet is gray. The button of a function that cannot be used at the moment is gray too.
- The button of a function that is on or off (for example, showing the minimap) looks pressed while it is on.
- The button of the search box is a text field. It has a list of the search history, and `Enter` finds the next match. `Tab` or `Esc` returns to the text.
- The arrow to the right of the **Open** button shows a list of recently used files and folders.

## Function key bar

It has 12 buttons, from `F1` to `F12`. A button shows the name of the function assigned to its key. While you hold down `Shift`, `Ctrl` or `Alt`, the names change to the functions assigned to that combination. The button of a key without an assignment is blank.

- Press a button to run its function.
- The buttons stand in groups of 4 (default) with a small gap between the groups. You can change the number of buttons in a group from 1 to 12 on the **Window** page of the common settings.
- On the same page you choose where the bar is placed (top or bottom).

## Tab bar

It is used to keep several documents in tabs. See [Several Documents: Tabs and Windows](tabs-windows.md).

## Text area

This is where you write. The line numbers, the ruler, the minimap and the scroll bars are described in [Text Area: Line Numbers, Ruler and Minimap](text-area.md), and splitting the view in [Split View](split-view.md).

The pane of the outline analysis is attached to the left or right of the text area. For how to use it, see "Outline Analysis" in the chapter "Commands: Search".

## Status bar

The bar at the very bottom of the window. [Status Bar](status-bar.md) describes what it shows.

## Tabs without these parts

In tabs that are not for editing a document (shell, preview, AI log), the toolbar and the function key bar are not shown. The status bar has only the message field or is not shown (for the shell and the preview, see the chapter "Features Only in MATSU Editor").

## Differences from SAKURA Editor

- The buttons of the function key bar are gray only when their function is not implemented. SAKURA Editor also grays them according to whether the function can be used at the moment.
- You can put the commands of plugins on the toolbar. If a plugin is not enabled, its button stays as an undefined button. SAKURA Editor loses such a button when it saves the toolbar.
- On macOS, the menu bar is that of macOS (it is not inside the window).

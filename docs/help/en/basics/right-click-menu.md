<!-- ja: e92cfa4a3316dd42 -->
# Right-Click Menu and Custom Menu

The menu that a right click shows is one of the custom menus. A custom menu is a menu that you make by putting functions in the order you like. Besides the right click, you can open one with a key, a toolbar button or a macro.

## Showing the right-click menu

- Right-click on the text.
- Press the menu key (application key). If your keyboard has one, it shows the right-click menu with any combination of `Shift`, `Ctrl` and `Alt`.
- Call the function **Right-Click Menu** (`F_MENU_RBUTTON`).

The menu appears slightly above the mouse pointer (4 pixels). It also appears at the pointer when you open it with a key.

When you right-click, the cursor moves to the clicked position. If you click inside the selection, however, the cursor does not move and the selection is kept, so that you can cut or copy it right away.

You can change the function of the right click in the row **Right-Click** of the table of **Key Assignment**. By default, it is the right-click menu with no key, with `Shift`, with `Ctrl` and with `Ctrl+Shift`. Nothing is assigned with `Alt`.

When the menu is open, press the letter of the access key of an item to run that item. If several items have the same letter, each press moves to the next of them. The same holds for an open submenu: you can press the access keys of its items.

## Default contents

The menu is the default menu of SAKURA Editor plus items only in MATSU Editor. It has these groups, divided by separators.

1. Undo, Redo
2. Cut, Copy, Paste, Delete
3. Copy Using CRLF, Copy Using LF, Copy Using CR, Copy Adding Line Breaks at Wraps, Paste Box
4. Select All
5. URL Encode, URL Decode, HTML Escape, HTML Unescape, Base64 Encode, Base64 Decode, One-liner (Registered One-liners, Enter a One-liner and Run, One-liner Settings), Generative AI (Registered Generative AI Destinations, Send with Instructions, Show AI Log, Generative AI Settings)
6. Tag Jump, Tag Jump Back
7. Copy Selected Lines, Copy Selected Lines as Quotation
8. Copy This File's Name, Copy This File's Path, Copy This File's Folder Path
9. Open Containing Folder, Open Command Prompt, Open Command Prompt As Admin, Open PowerShell, Open PowerShell As Admin, File Properties

The items only in MATSU Editor are **Copy Using LF** and **Copy Using CR**, the 6 items for encoding and decoding, **One-liner** and **Generative AI**. The access key of **One-liner** is `7`, and that of **Generative AI** is `8`. The contents of **Generative AI** are described in [Sending to Generative AI](../matsu-only/ai-send.md#menu).

If your settings file already has a saved right-click menu, the items only in MATSU Editor are added at the positions above once, when the settings are loaded (they are not added if their place is not in the menu or the menu is full). **Generative AI** is added after **One-liner** with version 4 of the menu. If you delete the items after they were added, they do not come back. In this way, a menu that you have changed yourself is not spoiled.

## Custom menus

There are 25 custom menus in all.

| Number | Purpose |
|---|---|
| 0 | Right-click menu |
| 1 to 23 | Custom menus with the contents you like. You open them with a key or a button |
| 24 | Tab menu. It appears when you right-click a tab |

- A menu can have a name (up to 32 characters) and up to 48 items. An item is a function or a separator, and an item with a function can have an access key.
- **Custom Menus** in the **Tool** menu lists the menus that have items, in the order of their numbers, with the right-click menu first.
- At first, only number 0 (right click), number 1 and number 24 (tab) have contents. Number 1 has **Open**, **Save**, **Next Window**, **Lower Case**, **Upper Case** and **Close**. Number 24 has items for saving, closing, re-opening the file, copying the path, opening the containing folder, and working with groups and tabs.

You change the contents of the menus on the **Custom Menu** page of the common settings. For each menu, you can set the name, the items, the access keys and **Display as Sub Menu**. You can also export a menu to a `.mnu` file and import it. When you press OK, the changes take effect in all open windows.

### Opening with a key

| Key | Menu |
|---|---|
| `Alt+1` to `Alt+9`, `Alt+0` | Custom menus 1 to 10 (functions `F_CUSTMENU_1` to `F_CUSTMENU_10`) |
| `Alt+Shift+1` to `Alt+Shift+9`, `Alt+Shift+0` | Custom menus 11 to 20 |
| `Ctrl+Shift+1` to `Ctrl+Shift+4` | Custom menus 21 to 24 |

You can put them on the toolbar as buttons. By changing the key assignment, you can open them with any key you like.

A function chosen from such a menu runs in the same way as an item of the menu bar. For this reason, functions that you choose while recording a key macro are recorded too.

## Differences from SAKURA Editor

- The right-click menu has items only in MATSU Editor (copying with LF and CR line breaks, encoding and decoding, One-liner, Generative AI).
- On the **Custom Menu** page of the common settings, no item is selected when you choose a menu or open the page (SAKURA Editor selects the first item when it opens). The access key is set with a text field and a button.

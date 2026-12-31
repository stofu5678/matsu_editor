<!-- ja: 093a67f7f53a94ac -->
<!-- not a name: 選択範囲 -->
# Custom Menu

Popup menus of your own, with the functions you like. You can make up to 25 of them. Open them with a key, with the mouse or from the **Tool** menu.

- Menu: Tool → Custom Menu lists the names of the menus that you made
- Functions: `F_CUSTMENU_1` to `F_CUSTMENU_24` (numbers 1 to 24), and `F_MENU_RBUTTON` (number 0, the right-click menu)
- Macro names: `CustMenu1` to `CustMenu24`, and `RMenu` for the right-click menu

## Numbers of the menus

| Number | Which menu | Function that opens it |
|---|---|---|
| 0 | Right-click menu. It opens when you right-click the document | `F_MENU_RBUTTON` |
| 1 to 23 | Custom menus for any use | `F_CUSTMENU_1` to `F_CUSTMENU_23` |
| 24 | The menu for a right-click on the tab bar (tab menu) | `F_CUSTMENU_24` |

Menu 24 can be opened with a key too (`F_CUSTMENU_24`).

## How to open them

### Keys

These are the default key assignments.

| Key | Menu that opens |
|---|---|
| `Alt+1` to `Alt+9`, `Alt+0` | 1 to 9, 10 |
| `Alt+Shift+1` to `Alt+Shift+9`, `Alt+Shift+0` | 11 to 19, 20 |
| `Ctrl+Shift+1` to `Ctrl+Shift+4` | 21 to 24 |

The application key (menu key) opens the right-click menu too. You can change the assignments on the **Key Assignment** page of the common settings.

### From the Tool menu

Tool → Custom Menu lists the names of the menus that have items. The right-click menu (number 0) comes first. Choose one to open that menu.

### From a macro

Call `CustMenu1` to `CustMenu24`, or `RMenu` for the right-click menu. These calls are not recorded in key macros.

## Where the menu opens

The popup opens at the mouse pointer, slightly (4 pixels) above it. This is also the position when you open it with a key. When it would go outside the window, it is moved to fit inside.

With a right-click, it opens where you clicked. When you clicked outside the selection, the cursor first moves there. When you clicked inside the selection, the selection stays (so that you can cut or copy it right away).

## What a menu contains

One menu can have up to 48 items. Each item is one of these.

- A function. Its name is the same as in the menus and in **Command List**. When a key is assigned, it is shown to the right of the name.
- A separator.
- Another custom menu. When **Display as Sub Menu** is on for that menu, it becomes a submenu. Otherwise it is a normal item that opens that menu when you choose it. It is also a normal item when it would open a menu that it is already inside.
- A list that is filled in when the menu opens, such as the recent files, the registered macros or the custom menus. When it has nothing to show, "(None)" is shown in gray.
- **One-liner** (only in MATSU Editor). A submenu with the list of the registered one-liners, **Enter a One-liner and Run...** and **One-liner Settings...**.
- **Generative AI** (only in MATSU Editor; function `F_AI_PROMPT_LIST`). A submenu with **Send as it is** (a submenu that lists the registered destinations), **Send with Instructions...**, a separator, **Show AI Log** and **Generative AI Settings...**. What they do is described in [Sending to Generative AI](../matsu-only/ai-send.md#menu).

Functions that cannot be run (those that this version does not have yet) are gray. Opening an empty menu shows nothing. Choosing an item runs it in the same way as an item of the main menu, and key macros record it in the same way.

You can give the names of items access keys. While the popup is open, pressing the key of that letter runs the item. When several items have the same letter, each press moves on to the next one. The key is shown after the name, as in `(F)`, according to the setting **Always display Access Key in ( )**.

### Items only in the right-click menu

Besides its own items, the right-click menu may show items of the keyword help. Even when the menu is empty, it opens when there are items of the keyword help.

## Making and changing menus

Edit the menus on the **Custom Menu** page of the common settings.

- Choose one of the 25 menus, and set its name (up to 32 characters) and **Display as Sub Menu**.
- Choose functions and add them to the items of the menu. You can also add separators, change the order and delete items. Each item can have an access key.
- **Export** writes the menu to a `.mnu` file, and **Import** reads one. The format is the same as that of the `.mnu` files of SAKURA Editor. Files in the format of another version cannot be read.
- When you press **OK**, the menus of all open windows change at once.

The items of the page are described in the chapter "Commands: Options (Common Settings)".

The menus are saved in the `[CustMenu]` section of `matsu.ini`.

### Items that MATSU Editor adds

The right-click menu contains items that are only in MATSU Editor (encoding and decoding the selected text, one-liners, generative AI). When a new version of MATSU Editor brings more of them, they are added once to a right-click menu that you saved (version 1 is copying with a line ending, version 2 encoding and decoding, version 3 one-liners, version 4 generative AI; generative AI goes after **One-liner** and is not added to a menu from which you deleted **One-liner**). Whether they were added is recorded in `nMatsuCustomMenuVer` of the `[CustMenu]` section. You can delete the added items afterward. SAKURA Editor does not read this key.

## Differences from SAKURA Editor

- The popups are drawn as popups of GPUI. Access keys cannot be underlined, so `(F)` is added after the name.
- The submenus **One-liner** and **Generative AI**, and the items of the right-click menu that are only in MATSU Editor, exist only in MATSU Editor.

<!-- ja: d447f8c51651b6b4 -->
# Command List

A list of all functions, by group. Choose a function to run it.

- Function name: `F_MENU_ALLFUNC`
- Menu: Help → Command List
- Default key: `Shift+F1`
- Macro: `CommandList()` (no arguments; not recorded in key macros)

## Screen

Two columns appear over the window. The left column has the groups, and the right column has the functions of the chosen group.

- The groups are the same, and in the same order, as in the command list of SAKURA Editor (15 groups: **File related**, **Edit related**, **Cursor related** ... **Support related**, **Other**).
- The functions are also in the same order as in the list of SAKURA Editor.
- The first key assigned to a function is shown to the right of it.
- A function that does not work in this version yet is in the list, but it is gray and cannot be chosen (as in the menus).

## Keys and mouse

| Key | Left column (groups) | Right column (functions) |
|---|---|---|
| `↑` `↓` | Chooses a group | Chooses a function |
| `Home` `End` | First or last group | First or last function |
| `PageUp` `PageDown` | None | Moves by 10 functions |
| `→` | Enters the right column (not for a group without functions) | Nothing happens |
| `Enter` | Enters the right column (not for a group without functions) | Runs the chosen function and closes the list |
| `←` | None | Goes back to the left column |
| `Esc` | Closes the list | Goes back to the left column |

- `Enter` on a gray function does nothing. The list stays open.
- You can also choose groups and functions with the mouse. Click a group to enter the right column. Click a function to run it.
- While the list is open, it receives all keys. They do not reach the document.
- On macOS, the keys to the right of the functions are written in the Mac style, as in the menus.

## Differences from SAKURA Editor

- SAKURA Editor shows a popup menu. MATSU Editor shows a list with two columns.
- The three groups that SAKURA Editor adds while it runs (registered macros, custom menus, and commands of plugins) are not in the list yet.
- The items do not have the letters that menu items have (access keys) yet.

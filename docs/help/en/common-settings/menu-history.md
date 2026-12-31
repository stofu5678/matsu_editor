<!-- ja: 7fe59f2e5fd70146 -->
# Manage History

Shows the history of recently used files and recently used folders in lists, where you can mark entries as favorites or delete them. The history of searches, replacements, Grep, external commands and current directories is listed too, and you can delete or edit it.

- Function name: `F_FAVORITE`
- Menu: Options → Manage History...
- Default key: none
- Macro: `OptionFavorite()` (no arguments; not recorded in key macros)

## Behavior

A window separate from the editor window opens. It has nine tabs, in the same order as in SAKURA Editor: **File**, **Folder**, **Exclude File/Folder**, **Search**, **Replace**, **GREP-File**, **GREP-Folder**, **Command** and **Current Dir**. The `Tab` key moves to the next tab (after the last tab, back to the first). When the tabs do not fit in one row, they continue in the next row.

- Each entry of a list has a **Favorite** check box
- Entries beyond the number that the menu shows are marked "(hidden)"
- These buttons delete entries: **All**, **Except Favorites**, **Missing** and **Selected**
- When you select an entry on the **File** or **Folder** tab and press **Add to Exclude List(X)**, its string goes to the top of the list **Exclude File/Folder**. Paths that contain a string of this list do not go into the history (those that are already in the history stay). The list holds up to 36 entries. When it is full, "The exclude list is full, so not everything could be added." appears
- The **Exclude File/Folder** tab has no favorite check boxes. You can delete with **All** and **Selected**
- This is what each tab can do

  | Tab | Favorite | Missing | Add to Exclude List | Add and edit |
  |---|---|---|---|---|
  | File, Folder | Yes | Yes | Yes | No |
  | Exclude File/Folder | No | No | No | Yes |
  | Search, Replace, GREP-File, Command | No | No | No | Yes |
  | GREP-Folder, Current Dir | No | Yes | No | No |

- **Add(I)** opens a window on top, where you enter a string. The string goes to the top of the list. Strings that are already in the list and strings that are too long (about 255 characters; about 1000 for a command) are not added. When nothing happens after you enter a string, it is one of these two. The comparison with the strings in the list is case-sensitive on **Search**, **Replace**, **Command** and **Current Dir**, and case-insensitive on **GREP-File**, **GREP-Folder** and **Exclude File/Folder** (as in SAKURA Editor)
- Double-click an entry, or select it and press `F2`, to open a window where you edit its string. The edited string goes to the same place. You cannot edit an entry so that it becomes the same as another one
- In the window for a string, `Enter` or **OK** accepts it, and `Esc` or **Cancel** gives up
- Only the **Replace** tab accepts an empty string (for replacements that delete text). The other tabs do not accept one
- On the **GREP-Folder** tab, **Missing** keeps an entry with several folders separated by `;` when at least one of them exists
- Click a heading above the list (**Favorite** on the left, the name of the tab on the right) to sort by that column. The first click sorts in ascending order ("▼" after the heading), and another click on the same column in descending order ("▲"). The left column sorts in the order of the history (newest first). The right column compares the strings without regard to uppercase and lowercase. Sorting changes only what you see, not the order of the history. Each tab remembers its sorting until the window is closed. The sorting stays when entries are deleted or another window changes the history
- Right-click the list to open a menu: **Edit**, **Add New**, **Add to Exclude List** (only on the file and folder tabs), **Delete All**, **Delete All Except Favorites**, **Delete Missing Paths** and **Delete Selected Items**. They do the same as the matching buttons and `F2`. What the tab cannot do is gray. A right-click does not change which entries are selected
- When another window changes the history, the list is updated, and the line at the bottom of the window shows the names of the tabs that changed, for example "History (File, Folder) has been updated, so the information being edited was discarded and the list was shown again." This line goes away when you move to another tab, press a delete button, or the window comes to the front again
- Changes are written to the history as soon as you make them
- The position and size of the window are remembered when it closes and used the next time it opens

How many entries the menus show is set on the [General](page-general.md) page of **Common Settings**. A lower number does not delete history (up to 36 entries are remembered).

The letters such as `(A)` after the names of the buttons are access keys, which you press together with `Alt`: **Add(I)**, **All(A)**, **Except Favorites(F)**, **Missing(N)**, **Selected(D)** and **Close(C)**. The letters are the same as in **History Management** of SAKURA Editor.

## Differences from SAKURA Editor

- The items of the right-click menu have no access keys such as `&E` in SAKURA Editor (letters that you press after the menu opens). The menu key (`VK_APPS`) does not open the menu either. The menu belongs to gpui-component, and the window has no way to pass letters to it
- When another window changes the history, SAKURA Editor updates the list and tells you when the window comes to the front. MATSU Editor looks at the history every half second, and when it finds a change, it updates the list and tells you at once (when the window is behind others, you see this when it comes to the front)
- When the list is sorted and is then updated because another window changed the history or entries were deleted, SAKURA Editor turns a descending order into an ascending one (its source calls a function that seems meant to keep the order, but this is the result). MATSU Editor keeps the descending order
- You move between the tabs with the `Tab` key instead of `Ctrl` with `PageDown` and `PageUp`
- **Add to Exclude List** also adds long paths as they are (SAKURA Editor refuses paths of 260 or more characters without a message). Strings that you type with **Add(I)** or edit are limited to about 255 characters
- An empty string is accepted only on the **Replace** tab (SAKURA Editor accepts one on every tab; MATSU Editor does not, so that lists such as the one of searches have no empty lines)
- When you delete the history of **Search** and the like, strings that another process remembered may come back when that process writes to the same settings file (SAKURA Editor uses one history in shared memory and does not have this problem)
- SAKURA Editor applies changes of the check boxes together, when the window closes or before a deletion. MATSU Editor applies each one at once. The result is the same

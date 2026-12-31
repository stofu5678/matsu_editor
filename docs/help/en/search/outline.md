<!-- ja: 3221b7e5a4b04544 -->
# Outline Analysis

Lists the structure of the document (functions, classes, headings and so on), so that you can select an item and move to its line.

- Menu: Search → Outline Analysis...
- Default key: `F11`
- Macro: `Outline(action)` (function name `F_OUTLINE`; the action is 0 to show, 1 to analyze again and show, 2 to switch between showing and closing. The menu and the key pass 0)

The list appears in a pane inside the editing window. There are also a command that switches between showing and closing (`F_OUTLINE_TOGGLE`) and commands that move through the marks of the list, forward and backward (`F_FUNCLIST_NEXT`, `F_FUNCLIST_PREV`). `F_OUTLINE_TOGGLE` is not in the menu. `F_FUNCLIST_NEXT` and `F_FUNCLIST_PREV` are **Next Function List Mark** and **Prev Function List Mark** in **Cursor Movement** in the **Edit** menu.

## Types of analysis

**Outline Analysis Method** on the **Screen** page of **File Type Settings** decides which type of analysis is used.

| Type | Name of the pane |
|---|---|
| C (for C/C++, the extension of the file name decides between C and C++) | C Function List / C++ Method Tree |
| Java | Java Method Tree |
| Python | Python Method Tree |
| Perl | Perl Function List |
| Visual Basic | Visual Basic Outline |
| PL/SQL | PL/SQL Function List |
| COBOL | COBOL Outline |
| Assembler | Assembler Outline |
| Erlang | Erlang Function List |
| TeX | TeX |
| HTML, XML | HTML, XML |
| Text | Text Topic Tree (the characters that start a heading are **Heading Marks** on the **Format** page of **Common Settings**) |
| WZ Hierarchy Text | WZ Hierarchy Text |
| Rule File | Rule File |
| Plugin | `Outline` of the running plugins appears among the choices |

When the selected type is neither one of SAKURA Editor nor one of a plugin, the topics of Text are used. The list of bookmarks does not depend on this setting. It is shown with **View Bookmark List...** in [Bookmark](bookmark.md).

## Using the pane

- The analysis runs in the background and does not stop the document. The result appears as a list or a tree.
- A click on an item moves the cursor there without moving the focus. `Enter` or a double-click moves the cursor and then returns the focus to the text. The Space key moves the cursor and leaves the focus in the pane.
- After you edit the document, the result remains but no longer follows the cursor. **Update** in the pane, `F11` while the pane has the focus, and switching to another tab analyze the document again. While the text has the focus and a pane of the same type is already open, `F11` only moves the focus to that pane.
- The pane can be docked at the left, right, top or bottom, or float over the text. Drag its border to change the size. In the right-click menu, choose **Left Docking**, **Right Docking**, **Top Docking**, **Bottom Docking** or **No Docking**. The position, the size and the sort order are remembered as settings.
- The right-click menu also has **Update**, **Expand All** and **Collapse All** (for a tree), **Delete Bookmark** and **Delete All Bookmarks** (for the list of bookmarks), and **Close**.
- The **Copy** button at the bottom of the pane copies the content of the list to the clipboard.

While the pane has the focus, the letter after the name of a control is its access key, used together with `Alt`. These are **Settings(S)** (only in the file tree), **Copy(C)** (when it is not grayed out) and **Ignore Blank Lines(B)** (only for bookmarks).

## Differences from SAKURA Editor

- A floating pane is not a separate window. It lies on top of the text.
- The floating pane has no check boxes to close it automatically or to move the focus (a docked pane returns the focus to the text after a move).
- In the built-in analyses, the column of each item is always 1, as in SAKURA Editor. `Outline` of a plugin can pass the column with `Outline.AddFuncInfo*`, and the pane shows this column and moves to it.

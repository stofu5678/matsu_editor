<!-- ja: a2dfe65729157823 -->
# Moving and Selecting with the Keyboard

The default key assignments of MATSU Editor are based on those of SAKURA Editor. This page lists the keys for basic work: moving, selecting, deleting and inserting. The keys of other functions are given as "Key" on the page of each function.

**Copy Key Assignment List** (`Ctrl+Q`) in the **Help** menu copies the list of keys to the clipboard. With **Command List** (`Shift+F1`) in the **Help** menu, you can choose a function by its name and run it.

## Moving

| Key | Behavior | Function |
|---|---|---|
| `←` `→` `↑` `↓` | Move by one character or one line | `F_LEFT` `F_RIGHT` `F_UP` `F_DOWN` |
| `Ctrl+←` `Ctrl+→` | Move to the left end or right end of the word | `F_WORDLEFT` `F_WORDRIGHT` |
| `Home` `End` | Move to the beginning or end of the line (wrapped lines) | `F_GOLINETOP` `F_GOLINEEND` |
| `Ctrl+Home` `Ctrl+End` | Move to the beginning or end of the file | `F_GOFILETOP` `F_GOFILEEND` |
| `PgUp` `PgDn` | Move up or down one page | `F_1PageUp` `F_1PageDown` |
| `Ctrl+PgUp` `Ctrl+PgDn` | Move up or down half a page | `F_HalfPageUp` `F_HalfPageDown` |
| `Ctrl+↑` `Ctrl+↓` | Scroll the text by one line without moving the cursor | `F_WndScrollDown` `F_WndScrollUp` |
| `Ctrl+H` | Bring the line of the cursor to the center of the window | `F_CURLINECENTER` |
| `Ctrl+[` `Ctrl+]` | Move to the matching bracket | `F_BRACKETPAIR` |
| `Ctrl+J` | Move to a line by its number | `F_JUMP_DIALOG` |

Other ways of moving (paragraphs, bookmarks, Tag Jump, the jump history and so on) are in the chapters "Commands: Edit" and "Commands: Search".

## Selecting

| Key | Behavior | Function |
|---|---|---|
| `Shift` + a moving key | Select the range you move over | `F_LEFT_SEL` and so on (the functions with `_SEL`) |
| `Ctrl+Shift+←` `Ctrl+Shift+→` | Move and select by words | `F_WORDLEFT_SEL` `F_WORDRIGHT_SEL` |
| `Ctrl+A` | Select everything | `F_SELECTALL` |
| `Ctrl+W` | Select the word at the cursor | `F_SELECTWORD` |
| `F6` | Begin (or end) selecting a range | `F_BEGIN_SEL` |
| `Esc` | Cancel the selection and the various modes | `F_CANCEL_MODE` |

After you begin a selection with `F6`, the moving keys extend it without `Shift`. Press `F6` again to return to normal movement with the selection kept. Anything that clears the selection (moving without selecting, typing, `Esc`) also ends this "lock" of the selection.

## Selecting a box

| Key | Behavior | Function |
|---|---|---|
| `Alt` + a moving key | Move and select a box | `F_LEFT_BOX` and so on (the functions with `_BOX`) |
| `Shift+F6` | Begin a box selection (the earlier selection is discarded, and a new box starts at the cursor) | `F_BEGIN_BOX` |

See [Box Selection and Editing Boxes](box-select.md) for the details.

## Deleting, copying and pasting

| Key | Behavior | Function |
|---|---|---|
| `Backspace` | Delete the character before the cursor | `F_DELETE_BACK` |
| `Del` | Delete the character at the cursor | `F_DELETE` |
| `Ctrl+Backspace` `Ctrl+Del` | Delete to the left end or right end of the word | `F_WordDeleteToStart` `F_WordDeleteToEnd` |
| `Ctrl+X` | Cut | `F_CUT` |
| `Ctrl+C` | Copy | `F_COPY` |
| `Ctrl+V` | Paste | `F_PASTE` |
| `Shift+Del` `Ctrl+Ins` `Shift+Ins` | Cut, copy and paste | `F_CUT` `F_COPY` `F_PASTE` |
| `Shift+F9` | Paste as a box | `F_PASTEBOX` |
| `Ctrl+Z` | Undo | `F_UNDO` |
| `Ctrl+Y` | Redo | `F_REDO` |

## Inserting

| Key | Behavior | Function |
|---|---|---|
| `Ins` | Switch between insert mode and overwrite mode | `F_CHGMOD_INS` |
| `Tab` | With several lines selected, insert a tab at the beginning of each line. Otherwise, insert a tab | `F_INDENT_TAB` |
| `Shift+Tab` | Remove a tab (or spaces) from the beginning of the selected lines. Without a selection, insert a tab | `F_UNINDENT_TAB` |
| `Space` | With several lines selected, insert a space at the beginning of each line. Otherwise, insert a space | `F_INDENT_SPACE` |
| `Shift+Space` | Remove one space from the beginning of the selected lines. Without a selection, insert a space | `F_UNINDENT_SPACE` |
| `Ctrl+Space` `Ctrl+/` | Input completion | `F_HOKAN` |
| `Alt+;` `Alt+:` | Insert the date or the time | `F_INS_DATE` `F_INS_TIME` |

What happens when you type is described in [Typing and the IME](typing.md), and input completion in [Input Completion](completion.md).

## Windows and the view

| Key | Behavior | Function |
|---|---|---|
| `Ctrl+Tab` `Ctrl+Shift+Tab` | Go to the next or previous window (tab) | `F_NEXTWINDOW` `F_PREVWINDOW` |
| `F4` `Shift+F4` | Split the view into top and bottom, or left and right (press again to undo the split) | `F_SPLIT_V` `F_SPLIT_H` |
| `Ctrl+1` `Ctrl+2` `Ctrl+3` | Show or hide the toolbar, the function key bar or the status bar | `F_SHOWTOOLBAR` `F_SHOWFUNCKEY` `F_SHOWSTATUSBAR` |
| `Ctrl+Wheel` | Enlarge or reduce the font | `F_SETFONTSIZEUP` `F_SETFONTSIZEDOWN` |

## Making your own key assignment

On the **Key Assignment** page of the common settings, you can assign other keys to each function. A key can have a function for each of the 8 combinations of `Shift`, `Ctrl` and `Alt`. The assignment is saved in the settings file `matsu.ini`.

In the same table, you can also assign functions to mouse clicks and to turning the wheel (see [Moving and Selecting with the Mouse](mouse.md)).

## Keys on macOS

On macOS, the `Ctrl` of SAKURA Editor is read as `Control` (`Control+S` saves, for example, the same as on Windows). `Alt` is the `Option` key. SAKURA Editor assigns nothing to `Cmd`, so only the basic shortcuts that most macOS apps have are assigned to it.

| Key | Behavior |
|---|---|
| `Cmd+C` `Cmd+V` `Cmd+X` | Copy, paste, cut |
| `Cmd+Z` `Cmd+Shift+Z` | Undo, redo |
| `Cmd+A` | Select all |
| `Cmd+S` `Cmd+O` `Cmd+N` `Cmd+P` | Save, open, new, print |
| `Cmd+F` `Cmd+G` `Cmd+Shift+G` | Find, find next, find previous |
| `Cmd+W` `Cmd+Q` `Cmd+,` | Close, quit all editors, common settings |
| `Cmd+←` `Cmd+→` | Move to the beginning or end of the line (add `Shift` to select) |
| `Cmd+↑` `Cmd+↓` | Move to the beginning or end of the file (add `Shift` to select) |
| `Cmd+Backspace` | Delete to the beginning of the line |
| `Option+Backspace` `Option+Del` | Delete by words |

`Cmd+H`, `Cmd+Option+H` and `Cmd+M` are left to macOS and the menus. Other combinations with `Cmd` do nothing.

You can change how the keys are read with `nMacKeyLayout` in the `[MATSU]` section of the settings file.

| Value | Meaning |
|---|---|
| `0` (default, also when the item is missing) | The standard described above |
| `1` | `Control` for everything. `Cmd` does nothing. Your hands move as in SAKURA Editor on Windows |
| `2` | The `Ctrl` of SAKURA Editor is read as `Cmd` (`Ctrl+S` is `Cmd+S`). Where `Cmd` clashes with a standard key of macOS, the meaning of macOS is used |

On a macOS keyboard, you may need the `fn` key to press the function keys (`F1` to `F12`).

## JIS and US keyboards

The assignments of SAKURA Editor are defined by the virtual key codes of Windows, and the names of the keys follow the positions on the Japanese (JIS) keyboard. MATSU Editor looks up an assignment by the character printed on the key. On a US keyboard, the assignments of the `^` key (for example, `F_COPYTAG` on `Ctrl+^`) are used with the `=` key. A symbol key whose character is on both keyboards works the same on both, and the others are on a key close to that position. The real position of the key cannot be used, because GPUI (the library that draws the screen) does not pass on the position of a key.

## Differences from SAKURA Editor

- On Windows and Linux, the assignments of SAKURA Editor are used as they are.
- The assignments of `Cmd` on macOS, `Option+Backspace`, `Option+Del` and `nMacKeyLayout` exist only in MATSU Editor.
- The positions of the symbol keys are approximate, as described in "JIS and US keyboards" above.

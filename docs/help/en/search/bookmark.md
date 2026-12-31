<!-- ja: fb7400b0eda43f88 -->
# Bookmark

Bookmarks are marks on lines, so that you can move to these lines later. The 5 functions are in **Bookmark** in the **Search** menu.

| Function | Menu | Default key | Macro (function name) |
|---|---|---|---|
| Set/Delete Bookmark | Bookmark → Set/Delete Bookmark | `Ctrl+F2` | `BookmarkSet` (`F_BOOKMARK_SET`) |
| Next Bookmark | Bookmark → Next Bookmark | `F2` | `BookmarkNext` (`F_BOOKMARK_NEXT`) |
| Prev Bookmark | Bookmark → Prev Bookmark | `Shift+F2` | `BookmarkPrev` (`F_BOOKMARK_PREV`) |
| Delete All Bookmarks | Bookmark → Delete All Bookmarks | `Ctrl+Shift+F2` | `BookmarkReset` (`F_BOOKMARK_RESET`) |
| View Bookmark List... | Bookmark → View Bookmark List... | `Alt+F2` | `BookmarkView` (`F_BOOKMARK_VIEW`) |

The **Bookmark** button of the search panel sets bookmarks too (the macro is `BookmarkPattern`, the function name `F_BOOKMARK_PATTERN`).

## Set/Delete Bookmark

Sets a bookmark on the line of the cursor, or removes it if there is one. When several lines are selected, each line from the first to the last line of the selection is switched on its own (when the selection ends at the start of a line, that line is included too).

A bookmark is a mark on the document, not an edit of the text. It does not mark the document as modified, even when you save, and undo does not affect it. When an edit adds or removes lines, the bookmark stays on its line.

## Next Bookmark and Prev Bookmark

Moves to the start of the next (previous) line with a bookmark after (before) the cursor.

- While the selection is locked, the move extends the selection.
- When the search option **Restart search from beginning(end)** is on, the search goes on from the other end after it reaches one end. It can go around once and stop at the line where it started. When it goes on from the other end, the status bar shows "▼Restarted search from top" ("▲Restarted search from bottom" for the previous bookmark).
- When no bookmark is found, the status bar shows "▽Not Found" ("△" for the previous bookmark). When the option **Display a message if not found** is on, a message box says "No bookmark was found forward (↓)." ("... backward (↑)." for the previous bookmark).

## Delete All Bookmarks

Removes all bookmarks of the document.

## View Bookmark List...

Lists the lines with bookmarks in the outline pane ([Outline Analysis](outline.md)). Select an item to move to its line. **Ignore Blank Lines** in the list leaves out blank lines.

## Bookmark Matching Lines

Sets a bookmark on every line that matches the search text. Existing bookmarks stay. Without a search text, nothing happens. It is the same as the button of the search panel and uses the conditions of the search panel (the `BookmarkPattern` macro does not read its arguments and uses the current conditions).

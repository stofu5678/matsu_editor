<!-- ja: 658786f710978955 -->
# Sorting the Selected Lines

Sorts the selected lines in ascending or descending order. The functions are in Edit → Formatting.

| Function name | Menu | Key | Macro |
|---|---|---|---|
| `F_SORT_ASC` | Sort Selected Lines Ascending | `Alt+A` | `SortAsc()` |
| `F_SORT_DESC` | Sort Selected Lines Descending | `Alt+D` | `SortDesc()` |

## The lines that are sorted

- The lines from the one where the selection starts to the one where it ends. However, the last one is included only when the selection ends after the first column of that line and the line has a line break.
- A last line without a line break is not sorted.
- When there is no selection, or there are no lines to sort (when you selected only inside a last line without a line break), nothing happens. No warning sound is played either.

## How they are sorted

- Lines are compared including their line breaks. They are compared by UTF-16 units, so the order can differ from the order of the code points. A line that is the beginning of another line (`ab` for `ab` and `abc`) comes first.
- The order of equal lines does not change (the sort is stable).
- After sorting, the sorted lines are selected, from the start of the first to the start of the line after them. The cursor goes to the start if it was in the first line before sorting, and otherwise to the end.
- When the order does not change, nothing is edited.

## With a box selection

The lines from the top to the bottom of the box are sorted by the characters in the columns of the box. A line that ends before the box has an empty key. The order of lines with the same key does not change.

When lines are wrapped, there is still a difference from SAKURA Editor in how the columns of a box sort are treated (it does not matter in normal use).

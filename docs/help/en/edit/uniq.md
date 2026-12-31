<!-- ja: c68e759e63334a3c -->
# Delete Consecutive Duplicate Lines

Removes each selected line that is the same as the line just before it. The idea is the same as `uniq` in UNIX. The function is in Edit → Formatting.

## How to run it

- Menu: Edit → Formatting → Delete Consecutive Duplicate Lines
- Key: `Alt+M`
- Macro: `Merge()`
- Function name: `F_MERGE`

## Behavior

- The affected lines are the same as for [Sorting the Selected Lines](sort.md) (from the line where the selection starts to the line where it ends; a last line without a line break is not touched).
- Lines are compared including their line breaks. Equal lines that are apart from each other are not removed. If you [sort](sort.md) first, equal lines come together.
- Afterwards the remaining lines are selected, from the start of the first to the start of the line after them. The cursor goes to the start if it was in the original first line, and otherwise to the end.
- When there is no selection, or there are no affected lines, nothing happens. With a box selection, nothing happens either, and no warning sound is played.
- When the lines have been examined, a message box shows how many lines were removed, or that there was nothing to remove. It also appears while a macro runs.

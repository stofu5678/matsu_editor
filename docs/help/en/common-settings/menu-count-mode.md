<!-- ja: 69f4721515a3927e -->
# Character Count Method

Switches whether the number of selected characters on the status bar is counted in characters or in bytes. It switches only the current window.

- Function name: `F_SELECT_COUNT_MODE`
- Menu: Options → Character Count Method
- Default key: none
- Macro: `SelectCountMode(mode)` (recorded in key macros)

## Arguments

| `mode` | Behavior |
|---|---|
| 0 | Switches between characters and bytes. Leaving out the argument is the same as 0 |
| 1 | Counts in characters |
| 2 | Counts in bytes |

Other numbers change nothing. In the menu, the current method has a check mark.

## Relation to the common settings

This function does not rewrite the common settings. The default method, which is kept in the file, is set by the item for counting in bytes (`DispSelectCountByByte`) in the table of the [Status Bar](page-status-bar.md) page of **Common Settings**.

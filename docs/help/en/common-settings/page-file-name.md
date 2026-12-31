<!-- ja: f40fd47885d3bbc1 -->
# Common Settings: File Name Display

Shortens the paths of files that the windows show, or replaces parts of them with names that you set. The keys are in the `[Nickname]` section (not in `[Common]`).

## Long path ellipsis

| Item | Key | Default | Behavior |
|---|---|---|---|
| Long path ellipsis | `bShortPath` | On | Shows long paths shortened, with the middle left out |
| Chars | `nShortPathMaxWidth` | 100 (0 to 9999) | The most characters that a shortened path has |

## Simple File Name Display

A table that replaces a part of a path with another name.

| Column | Key | Behavior |
|---|---|---|
| Before Replacement | `From00`, `From01` ... | The part of the path to replace. Up to 259 characters |
| After Replacement | `To00`, `To01` ... | The name to show. Up to 259 characters |

- The number of rows is written to `ArrNum`. There can be up to 16 rows
- When you press OK, all windows show paths with this table

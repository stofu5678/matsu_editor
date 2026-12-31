<!-- ja: 5db22a537c9624de -->
# Common Settings: Search

Sets how search, Grep and Tag Jump work. The keys are in the `[Common]` section. The page is called **Search** in the dialog, but inside SAKURA Editor it is the page of Grep (`IDD_PROP_GREP`).

## Search/Replace/Grep

| Item | Key | Default | Behavior |
|---|---|---|---|
| Use word at cursor as default search text | `bCaretTextForSearch` | On | When a search starts, the word at the cursor becomes the initial search text |
| Use search conditions of other views in Search Up/Down | `m_bInheritKeyOtherView` | On | **Next** and **Prev** take over the search string and the conditions that were last used in another view |
| Regex library name | `szRegexpLib` | Empty | Not available |

When **Use search conditions of other views in Search Up/Down** is off, **Next** and **Prev** search with the search string and the conditions that the view itself used before (if the view has no search string yet, with the ones used last). For regex MATSU Editor uses its own implementation (`matsu-regex`), and you do not choose a library.

## Grep

| Item | Key | Default | Behavior |
|---|---|---|---|
| Confirm saving when closing Grep results | `bGrepExitConfirm` | Off | Asks whether to save when you close a window with Grep results |
| Display Results in real time | `bGrepRealTime` | Off | Shows the results of a running Grep as they are found |

## Tag Jump using Grep results

| Item | Key | Default | Behavior |
|---|---|---|---|
| Tag Jump using Enter key | `bGTJW_RETURN` | On | Pressing `Enter` on a line of the results moves to that place |
| Tag Jump using double-click | `bGTJW_LDBLCLK` | On | Double-clicking a line of the results moves to that place |

## Tag Jump

| Item | Key | Default | Choices |
|---|---|---|---|
| Search Tag file | `nTagJumpMode` | If hit, don't search next file (1) | Don't search next file (0), If hit, don't search next file (1), Search next file (3) |
| Search Tag file by Keyword | `nTagJumpModeKeyword` | Search next file (3) | Four choices: the three above and If exact match, don't search next file (2) |

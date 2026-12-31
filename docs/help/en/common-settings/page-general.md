<!-- ja: 69dd629c55c30872 -->
# Common Settings: General

Sets how the cursor moves, scrolling, the number of history entries, and the confirmations when closing. The keys are in the `[Common]` section.

## Cursor

| Item | Key | Default | Behavior |
|---|---|---|---|
| Free Cursor | `bIsFreeCursorMode` | Off | The cursor can also be placed to the right of the end of a line |
| When moving between words stop at each boundary | `bStopsBothEndsWhenSearchWord` | Off | Movement by words stops at both ends of a word |
| When moving between paragraphs stop on each boundary | `bStopsBothEndsWhenSearchParagraph` | Off | Movement by paragraphs stops at both ends of a paragraph |
| Clicking on the window to gain focus does not move the cursor | `NoCaretMoveByActivation` | Off | The click that activates a window in the background does not move the cursor |

For the item about clicking, on Windows a press of the button within 150 milliseconds after the window became active counts as the click that activates it. On macOS and Wayland, MATSU Editor uses the "first click" that the OS reports.

## Cursor Style

| Item | Key | Default |
|---|---|---|
| Windows Style | `nCaretType` (0) | Selected |
| MS-DOS Style | `nCaretType` (1) | |

## Task Tray

| Item | Key | State |
|---|---|---|
| Use Task Tray | `bTaskTrayUse` | Not available |
| Stay Resident in Task Tray | `bTaskTrayStay` | Not available |
| Shortcut key of the left-click menu | (no key) | Not available |
| Confirm when closing multiple editor windows | `bCloseAllConfirm` | Off |
| When closing all MATSU Editors, confirm closing editor windows | `bExitConfirm` | Off |

MATSU Editor runs as one process and does not use the task tray.

## Scroll

| Item | Key | Default | Behavior |
|---|---|---|---|
| Number of lines | `nRepeatedScrollLineNum` | 3 (1 to 10) | Number of lines to move while an up or down key is held |
| Slightly smoother | `nRepeatedScroll_Smooth` | Off | Not available |
| Scroll by pages when the wheel is turned together with | `nPageScrollByWheel` | Not used | Turning the wheel together with the chosen key or button moves by pages |
| Scroll sideways when the wheel is turned together with | `nHorizontalScrollByWheel` | Not used | In the same way, moves sideways |
| Cache Display | `bUseCompotibleBMP` | On | Not available |

What to combine with the wheel is one of six choices: not used, the middle button of the mouse, side button 1, side button 2, the `Ctrl` key and the `Shift` key.

**Slightly smoother** would only change the drawing on the way, and GPUI cannot draw in the middle of a command. The result of the movement is the same. For **Cache Display** there is nothing to keep, because GPUI does the drawing itself.

## History

| Item | Key | Default | Behavior |
|---|---|---|---|
| Maximum File History | `nMRUArrNum_MAX` | 15 | Number of files to show, from 0 to the limit |
| Maximum Folder History | `nOPENFOLDERArrNum_MAX` | 15 | Number of folders to show, from 0 to the limit |
| Clear History... (files, folders) | None | | Deletes the history of files or of folders right after you confirm. This is written to the file, and closing the dialog with **Cancel** does not bring it back |

The limit is 36 (`matsu_config::history::MAX_MRU`). The history itself remembers up to 36 entries. Lowering the maximum (even to 0) only shows fewer entries and does not delete the history.

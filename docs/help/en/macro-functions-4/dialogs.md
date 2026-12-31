<!-- ja: b71ae633fed97e81 -->
# Macro Functions (4): Dialogs and Waiting

Tables of the functions that ask the user something (message boxes, input box, choosing files and folders, pop-up menu), and of `Sleep`, which waits for some time. The common rules are at the [start of this chapter](index.md).

- "Recorded in key macros" is "No" in all rows.
- All functions make the macro wait until there is an answer (or until the time is over). The window keeps working while the macro waits. You can also stop the macro.
- The title of the message boxes and the input box is "MATSU Editor macro", that of the dialog for opening a file is "Open a file", and that of the dialog for the name to save under is "Save as". The title of the dialog for choosing a folder is the message that you give, or "Select a folder" if you give none.
- The length of strings is counted in UTF-16 units.

## Message boxes

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `MessageBox` | 1 message (string), 2 type? (number; 0 if omitted) | Number | Shows a message and waits until it is closed. Returns the number of the button that was pressed. The type chooses the buttons and the icon (see the tables below). | No | The default button and the modality in the type are not read. Of the icons, only error and warning look different (question and information look the same). |
| `ErrorMsg` | 1 message (string) | Number | Shows a box with the error icon and only "OK" | No | The return value is 1 |
| `WarnMsg` | 1 message (string) | Number | Shows a box with the warning icon and only "OK" | No | The return value is 1 |
| `InfoMsg` | 1 message (string) | Number | Shows a box with the information icon and only "OK" | No | The return value is 1 |
| `OkCancelBox` | 1 message (string) | Number | Shows a box with the question icon, "OK" and "Cancel" | No | OK is 1, and Cancel is 2 |
| `YesNoBox` | 1 message (string) | Number | Shows a box with the question icon, "Yes" and "No" | No | Yes is 6, and No is 7 |

All 6 can be statements in a `.mac` key macro. They show the box and wait until it is closed. The return value is thrown away. A statement without a message does nothing.

### Types of MessageBox

The type has the same values as `MessageBox` of Windows. It is the sum of the type of the buttons (the lower 4 bits) and the icon (the next 4 bits).

| Value | Buttons | Text on the screen |
|---|---|---|
| 0 | OK | "OK" |
| 1 | OK and Cancel | "OK" "Cancel" |
| 2 | Abort, Retry, Ignore | "Abort" "Retry" "Ignore" |
| 3 | Yes, No, Cancel | "Yes" "No" "Cancel" |
| 4 | Yes, No | "Yes" "No" |
| 5 | Retry and Cancel | "Retry" "Cancel" |
| 6 | Cancel, Try again, Continue | "Cancel" "Try again" "Continue" |

| Value | Icon |
|---|---|
| 16 (0x10) | Error |
| 32 (0x20) | Question |
| 48 (0x30) | Warning |
| 64 (0x40) | Information |

- A value of 7 or more for the buttons gives a box with "OK". If the value for the icon is not one of the 4 above, there is no icon.
- The returned numbers are the ones of Windows.

| Button | Number |
|---|---|
| OK | 1 |
| Cancel | 2 |
| Abort | 3 |
| Retry | 4 |
| Ignore | 5 |
| Yes | 6 |
| No | 7 |
| Try again | 10 |
| Continue | 11 |

- When the box is closed without pressing a button, the number of Cancel is returned if there is a Cancel button, otherwise the number of the last button.

## Input box

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `InputBox` | 1 message (string), 2 initial value? (string), 3 maximum length? (number) | String | Shows a dialog with a field for text. When it is closed with "OK", returns the text of the field. When it is canceled, returns an empty string. | No | No difference |

- The message is above the field. The initial value is in the field.
- The maximum length is the length of the text that can be typed in the field. If it is omitted, or 0 or less, it is 260.
- An initial value longer than the maximum length is cut to that length (not in the middle of a character).

## Choosing files and folders

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `FileOpenDialog` | 1 default file name? (string), 2 filter? (string) | String | Shows the dialog where you choose one file to open. Returns the full path of the chosen file. When it is canceled, an empty string. | No | The filter is not used (the dialog of the OS does not take it) |
| `FileSaveDialog` | 1 default file name? (string), 2 filter? (string) | String | Shows the dialog where you choose the name of a file to save. Returns the full path of the chosen name. When it is canceled, an empty string. | No | The filter is not used |
| `FolderDialog` | 1 message? (string), 2 default folder? (string) | String | Shows the dialog where you choose a folder. Returns the full path of the chosen folder. When it is canceled, an empty string. | No | The message is used as the title of the dialog |

- In the default file name of `FileOpenDialog` and `FileSaveDialog`, the part up to the last separator (`\` or `/`) is the folder, and the rest is the file name. If the folder exists, the dialog starts there and shows the file name. A name without a separator is shown as the file name as it is. A string that ends with a separator is a folder without a file name. If the folder does not exist, the dialog starts at its usual place, such as the folder of the document.
- If the default folder of `FolderDialog` is a folder that exists, the dialog starts there. Otherwise it starts at its usual place.
- A default file name or a default folder of 260 characters or more is an error of the arguments.
- On Linux without the component for file dialogs (xdg-desktop-portal), the dialogs cannot be shown. An error appears on the screen, and the functions return an empty string.

## Pop-up menu

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `CreateMenu` | 1 position (number), 2 menu (string) | Number | Shows a pop-up menu made from the string. Returns the number of the chosen item. 0 when it is closed without choosing anything, and when there is no item that can be chosen. | No | The mark for a "new column" is not used |

- With position 1, the menu appears at the cursor (at the mouse pointer when the cursor is outside the text area). Anything other than 1 is the position of the mouse pointer.
- The items are numbered from 1. Separators and the headings of submenus have no number. The items in submenus are numbered in the same series as the whole menu.

### The string of the menu

It is a list of items separated by `,`.

- An item that is only `-` is a separator.
- An item that starts with `[` can have marks. The characters up to `]` are the marks. The name of the item starts after `]`.

| Mark | Meaning |
|---|---|
| `C` | Adds a check mark |
| `D` | Makes the item impossible to choose |
| `R` | Adds a radio mark. MATSU Editor has no radio mark that differs from the check mark, so it shows the same check mark as `C`. |
| `S` | Makes the item the heading of a submenu. The next items are in the submenu. |
| `E` | Closes the submenu. Each one closes one level. |
| `B` | New column (it is read, and does nothing) |

- Characters that are not marks are skipped.
- When a name starts with `[`, write empty marks in front of it, as in `[][name]`.
- A `,` inside `"` does not separate items. The `"` stay in the name of the item.
- Empty items are not counted. A submenu that you forgot to close is closed at the end.
- A space before the marks makes them a part of the name (`" [E]x"` is an item with the name ` [E]x`).

## Sleep

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `Sleep` | 1 time (number, in milliseconds) | Number | Waits for the given time. The return value is 0. | No | When `Sleep` is called as a function, a negative number is the same as 0. When it is a statement in a `.mac` file, a negative number is an error, and the macro stops. |

The window keeps working while the macro waits.

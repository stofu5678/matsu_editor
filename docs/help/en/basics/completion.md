<!-- ja: b0c1cacac043c165 -->
# Input Completion

Input completion takes the first characters of a word you have begun, shows a list of candidates, and finishes the word with the one you choose. Use it when you type the same words many times.

## How to use it

1. Type the first few characters of a word.
2. Press `Ctrl+Space` or `Ctrl+/` (function `F_HOKAN`, **Input Completion** in the **Tool** menu).
3. When the candidates appear, choose one and confirm it.

What happens after you press the key depends on the number of candidates.

| State | Behavior |
|---|---|
| There is no word before the cursor | No list appears, and the status bar shows "There are no completions." |
| No candidates | No list appears |
| One candidate | It is inserted at once |
| Several candidates | A list appears below the beginning of the word, with the first candidate selected |

## Keys in the list

While the list is shown, keys go to the list first.

| Key | Behavior |
|---|---|
| `↑` `↓` `PgUp` `PgDn` `Home` `End` | Choose a candidate |
| `Enter`, `→` | Insert the selected candidate |
| `Tab` | Insert the selected candidate (when confirming with `Tab` is turned on, on the **Support** page of the common settings) |
| `Esc` | Close the list |
| A character, `Backspace` | The list stays, and the candidates are narrowed down to match the word before the cursor. The list closes when no word or no candidate is left |
| Other keys | Work as editing functions |

Clicking with the mouse, moving the cursor and running another function also close the list.

When a candidate is inserted, it replaces the word before the cursor (with "Ap" typed and "apple" chosen, the result is "apple"). One undo takes it back.

Which keys confirm (`Enter`, `Tab`, `→`) is set on the **Support** page of the common settings.

## Where the candidates come from

The candidates are collected according to the file type of the document. On the **Support** page of **File Type Settings**, you choose among the following.

- A file with a list of words
- The words in the open document
- The keywords of the keyword sets (**From Keyword Set**)

On the same page, you decide whether upper and lower case are treated as the same. Plugins can also supply candidates. A plugin is asked only once, when the list is opened, and is not called again while the candidates are narrowed down (a difference from SAKURA Editor).

If the dictionary of the keyword help has a meaning for a candidate, it appears beside the list.

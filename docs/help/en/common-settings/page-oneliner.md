<!-- ja: 2b4d10f90fbca24b -->
# Common Settings: One-liner

The list of the registered one-liners (a feature only in MATSU Editor; ADR-0029). SAKURA Editor does not have this page. It comes after the **Shell** page. How to use one-liners is in the chapter "Features Only in MATSU Editor".

You can also open this page with **One-liner Settings...** (`F_ONELINER_SETTINGS`) below **One-liner** in the **Tool** menu.

The keys are in the `[OneLiner]` section. The page is built like the **Macro** page: a list of 50 slots, and below it the fields of the slot chosen with Id. Edit the fields and press **Apply** to put them into the list.

## Fields

| Field | Behavior |
|---|---|
| Name | Name of the one-liner |
| Id | Number of the slot (0 to 49) |
| Command | The command to run, written in one line. The selected text (the whole document when nothing is selected) is passed to the standard input, and the output goes to the place of the result |
| Place of the result | Choose **Replace**, **On the next line** or **Output window** |

What is sent to generative AI is on another page, [Generative AI](page-ai.md). The column **State** of the list is normally empty. A slot that could not be moved to the page for generative AI at startup (one with `AI[nnn]=1` left in `[OneLiner]`) is gray and shows "Generative AI slot". That slot does not run as a one-liner. You cannot change it on this page, and its keys stay as they are when you press OK. Make room on the **Generative AI** page, and it is moved at the next start.

## Values that are not accepted

**Apply** refuses values that cannot be written to the file and shows the reason. While you type, a red note appears below the field. Nothing is cut off.

- Values with a line break
- Names of 64 or more UTF-16 units
- Commands of 1024 or more units
- A name without a command (because the file drops slots that have no command)

## When you press OK

`[OneLiner]` is written under the lock. The history of the input dialog (`Recent`) and keys that MATSU Editor does not know stay as they are in the file. Cancel writes nothing. The windows read what was written when they use it, so it takes effect at once.

<!-- ja: 3b8f2ee606a81c92 -->
# Control Code Input

Inserts a control character that you cannot type (such as ESC), chosen from a list.

## How to run it

- Menu: Edit → Insert → Control Code Input...
- Key: no default assignment
- Macro: `CtrlCodeDialog()` (opens the dialog), `CtrlCode(code)` (inserts the code directly)
- Function name: `F_CTRL_CODE_DIALOG` (dialog), `F_CTRL_CODE` (input)

## Dialog

A list of the 33 control characters (0x00 to 0x1f and 0x7f) appears. It has the following columns.

| Column | Example |
|---|---|
| Code | `0x1B` |
| Sign | `^[` (DEL is `^?`) |
| Name | `ESC` |
| Description | A description of the character |

- At first, the first line is selected.
- **OK**, `Enter` or a double-click on a line inserts the character of that line. `Esc` cancels.
- You can also choose directly with a key. The letters `A` to `Z` are 0x01 to 0x1a. The keys `@ [ \ ] ^ _ /` are NUL, ESC, FS, GS, RS, US and DEL, in this order. On a US keyboard, `@` is at the position of the backquote key, so that key also selects NUL.

The chosen code is inserted as `CtrlCode(code)`. It is therefore also recorded in key macros.

**OK** is `Alt+O` and **Cancel(X)** is `Alt+X`. A letter pressed while holding `Alt` does not choose a code; it works as an access key.

## Behavior of `CtrlCode`

- The argument is the code (a number).
- CR and LF are also inserted as they are. They are not changed to the line ending of the document.
- After the insertion, the indent of the previous line is continued, as when you press Enter (when auto-indent is on).

## What is not possible yet

The dialog has no help button.

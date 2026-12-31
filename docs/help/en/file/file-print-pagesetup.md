<!-- ja: cad530f17b301d01 -->
# Page Setup

Shows the dialog that sets the layout for printing.

- Function name: `F_PRINT_PAGESETUP`
- Menu: File → Page Setup...
- Default key: `Ctrl+Alt+P`
- Macro: `PrintPageSetup()`

The **Page Setup...** button of the preview opens it too. You can use it without opening the preview.

## Behavior

There are 8 sets of print settings. The **Setup Profile** field of the dialog selects the set to edit. **Change Name** changes the name of a set.

When you press **OK**, the following happens.

- The 8 sets are saved
- The current type (the kind of the document) uses the set you selected from now on
- An open preview makes its pages again with the new settings

### Settings

| Item | Meaning |
|---|---|
| Halfwidth Font, Fullwidth Font | The fonts used for printing |
| Font Height | The height of the characters (1/10 mm) |
| Line Spacing | The space between lines (%) |
| Columns, Column Space | The number of columns on a page, and the space between them (mm) |
| Paper Size, Orientation | The size of the paper, and portrait or landscape |
| Margin (Top, Bottom, Left, Right) | The width of the margins (mm) |
| Print Line Numbers | Prints the line numbers |
| ASCII Word Wrap | Does not wrap in the middle of an English word |
| Cannot start a line, Cannot end a line, Hang line breaks, Hang punctuation | The rules for characters at the start and the end of a line |
| Print Color | Prints the colors of the text |

The dialog also shows **Chars per Line** and **Lines per Column**. They are calculated from the settings.

When you use this dialog without opening the preview, the width of the line numbers is calculated with the minimum number of digits.

## Number fields

The fields Font Height, Line Spacing, Columns, Column Space and Margin (Top, Bottom, Left, Right) have ▲▼ buttons on the right. Each press adds or subtracts 1. If you hold a button down, the value starts to move after 0.5 seconds, every 0.1 seconds, by 5 after 2 seconds and by 20 after 5 seconds. In a field, `↑` and `↓` change the value by 1, and holding them down follows the key repeat of the OS. The ranges are the same as in SAKURA Editor (Font Height 7 to 200, Line Spacing 0 to 150, Columns 1 to 4, Column Space 0 to 30, margins 0 to 50), and the value stops at the ends. Counting starts from the number typed in the field. A number outside the range is corrected into the range.

## Using the keyboard

A character such as `(1)` or `(F)` after the name of a part is an access key, used together with `Alt`. Hold `Alt` and press the character: a button is pressed, a check box is switched, an orientation is selected, or the focus moves to a number field or a header or footer field. This also works while you are in an input field, and the character is not typed. The characters are the same as in the Page Setup of SAKURA Editor. **OK** is `Alt+O`.

For the choices **Setup Profile**, **Halfwidth Font**, **Fullwidth Font** and **Paper Size**, clicking the name opens the list. Pressing `Alt` and the character moves the focus to the field without opening the list (the same as in SAKURA Editor). In a closed field with the focus, `↑` `↓` `Home` `End` `PageUp` `PageDown` change the selection at once, and `F4` and `Alt+↓` open the list. An open list works with the same keys, `Enter` selects, and `Esc` closes it. Closing it with `Esc` leaves the selection as it was before.

## Differences from SAKURA Editor

- Holding down `↑` or `↓` in a field does not speed up (the value moves by 1 at the key repeat of the OS)
- The dialog does not have a help button yet

<!-- ja: 0b701e05fb8a10c4 -->
# Typing and the IME

What you type is inserted at the cursor. Text in Japanese and some other languages is entered through an IME (input method), which converts what you type. While you compose such text, it appears underlined right in the document.

## Insert mode and overwrite mode

The `Ins` key switches between insert mode and overwrite mode (function `F_CHGMOD_INS`). You can also double-click the `INS` / `OVR` field of the status bar.

- Insert mode: what you type is inserted at the cursor. The cursor is a thin bar.
- Overwrite mode: each character you type replaces the character to the right of the cursor. The cursor is a box as wide as the character.

With **Cursor Style** in the common settings, you choose the shape of the cursor: Windows style (a bar) or MS-DOS style (a box, half as high in insert mode).

Overwrite mode works as follows in detail.

- At the end of a line, characters are inserted.
- If **Don't overwrite existing line breaks** (on by default) on the **Editing** page of the common settings is off, typing at the end of a line removes the line break and joins the next line.
- If you turn on **Keep columns aligned when overwriting**, the columns after the cursor stay in place when the new character and the replaced one have different widths: spaces are added (and when a full-width character is typed, the next character is taken away too). It is off by default.
- If text is selected, what you type replaces the selection, both in insert mode and in overwrite mode.
- A line break that you type is inserted. It does not overwrite anything.

## Typing to the right of the end of a line (Free Cursor)

If you turn on **Free Cursor** on the **General** page of the common settings, you can put the cursor to the right of the end of a line, where there is no text. When you type there, the gap from the end of the line to the cursor is filled with spaces, and then the character is inserted. It is off by default.

You can also put the cursor to the right of the point where a wrapped line is folded (an end in the middle of the line). You get there with a click, or by moving with the up and down keys, which keep the column. From there, the left key goes back one column at a time, and the right key goes to the beginning of the next row. The cursor can go as far as the wrap column (in a line of half-width characters only, the fold is exactly at the wrap column, so there is no gap to go to). When you type, the gap from the fold to the cursor is filled with spaces, and then the character is inserted.

## What else happens when you type

What happens automatically when you type a character or press `Enter` is decided by the settings of the file type of the document (which is chosen by the extension). They are on the **Screen** page of **File Type Settings**.

- Auto-Indent: when you start a new line with `Enter`, it takes over the whitespace at the beginning of the line before it.
- Smart-Indent: indents to match the brackets, in languages like C. A plugin can do this too.
- Other settings on the same page delete the whitespace at the end of a line on a line break, insert spaces for a tab (soft tabs), and so on.

These settings are described in the chapter "Commands: Options (File Type Settings) and Window".

## Typing with an IME

The text you are composing is in the document provisionally and is underlined. When you commit it, the underline goes away. When you cancel it, the text goes away.

- All changes during one composition (from the first underline until you commit or cancel) are taken back by undo (`Ctrl+Z`) as one step.
- The window with the candidates of the IME appears near the text you are composing.
- If you start composing in the empty space to the right of the end of a line, spaces are inserted first. If you cancel the composition, those spaces go away too.
- When you commit in overwrite mode, as many characters to the right are replaced as you committed. If a range was selected when you started composing, nothing more than that is replaced.
- If a line is very long (in huge files), only a part before and after the text you are composing is passed to the IME. Because of this limit, IMEs have not been tested thoroughly on long lines ("What remains for huge files" in `docs/sakura-gaps.md`).

### State of the IME at the start (Windows only)

With **IME State at Editor Startup** on the **Window** page of **File Type Settings**, you can decide for each file type whether the IME is on or off, and its input mode, when a document is opened. This setting works only on Windows. macOS and Linux do not let an app decide the state of the IME, so the items are gray there.

### Reconverting

**Reconvert** (`F_RECONVERT`, in the **Edit** menu) lets the IME convert the text around the cursor once more.

- Windows: the selected text or the text at the cursor is passed to the IME. The range that the IME decides on is selected and replaced with the result of the conversion.
- macOS and Linux: a program has no way to start a reconversion, so when you call the function, the status bar shows the reason. Use the key for reconversion of the input method of the OS.

## Differences from SAKURA Editor

- Reconverting is not available on macOS and Linux (as described above).
- The state of the IME at the start works only on Windows.
- Using an IME on long lines of huge files has limits.

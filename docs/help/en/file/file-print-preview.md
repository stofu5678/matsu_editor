<!-- ja: fbcdacae9f1373d9 -->
# Print Preview

Shows on the screen how the printed pages will look.

- Function name: `F_PRINT_PREVIEW`
- Menu: File → Print Preview
- Default key: `Ctrl+Shift+P`
- Macro: `PrintPreview()`

## Behavior

The preview appears inside the window, in place of the document. A bar with buttons is at the top.

| Button | Behavior |
|---|---|
| Print... | Shows the print dialog of the OS and prints (same as [Print](file-print.md)) |
| Prev / Next | Moves between the pages |
| Zoom Out / Zoom In | Changes the display size |
| Printer | Shows the printer settings dialog (Windows only, see below) |
| Page Setup... | Shows the [Page Setup](file-print-pagesetup.md) dialog |
| Help | Opens this page (the `H` and `F1` keys open it too) |
| Close | Closes the preview and returns to the document |

The bar shows the current page and the number of pages, such as "Page 3/10". It also shows the paper in use, such as "A4  Portrait". `Esc` closes the preview too.

The preview is made from a copy of the document at the time it was opened. If the document changes while the preview is open, the pages do not change. When you change Page Setup, the pages are made again.

## The Printer button (Windows)

The **Printer** button (you can also press the `R` key) shows the print setup dialog of Windows. The dialog opens with the printer of the current Page Setup (or the default printer if none is remembered), and with the paper size and orientation of the settings. When you press OK, the printer you chose and the paper size and orientation you set in the dialog go into the current Page Setup (they are also written to the settings file). Previews that are open in other windows make their pages again with those settings. If you cancel, nothing changes.

When the dialog returns a paper that is not in SAKURA Editor's list of papers (such as a user-defined paper), or the printer driver returns no value for an item, the current value of the settings is kept.

macOS and Linux do not have this button. There you choose the printer when printing, in the print panel (macOS) or the print dialog (Linux) of the OS.

## Differences from SAKURA Editor

As in SAKURA Editor, this command opens and closes the preview (calling it while the preview is open closes it). Keys pressed in the preview do not reach the document, so from the keyboard you close it with `Esc` or the **Close** button. When a macro calls this command, the macro goes on without waiting for the preview to close. This is the same as in SAKURA Editor.

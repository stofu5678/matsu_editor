<!-- ja: 98ff88f3c00dfce7 -->
# Print

Prints the document.

- Function name: `F_PRINT`
- Menu: File → Print...
- Default key: `Ctrl+P`
- Macro: `Print()`

## Behavior

1. The [Print Preview](file-print-preview.md) opens
2. The print dialog of the OS appears. Choose the printer, the number of copies and so on there
3. After printing, the preview closes and you are back in the document. If you cancel the dialog, the preview stays

When there is no page to print (for example because the document is empty), the preview shows "The page is blank, there is nothing to print."

The page size, the margins, the font and so on are set in [Page Setup](file-print-pagesetup.md).

## Differences from SAKURA Editor

The choice of the printer is left to the print dialog of the OS. On Windows, the print dialog opens with the printer that Page Setup remembers and with the paper size and orientation of the settings, and the printer you choose is remembered in the settings. You can also choose the printer and the paper with the **Printer** button of the preview ([Print Preview](file-print-preview.md)). On macOS and Linux, the printer is not remembered in the settings. The print panel and the print dialog remember what was used last (see the entry on printing in `docs/sakura-gaps.md`).

<!-- ja: dab2cc584f5aecbe -->
# Re-Open

Reads the current file from the disk again. You can also choose the encoding to read it with.

The **Re-Open with Encoding** submenu of the **File** menu has 10 functions. They behave in the same way and differ only in the encoding used for reading, so they share this page.

| Menu item | Function name | Encoding | Macro | Default key |
|---|---|---|---|---|
| Re-Open | `F_FILE_REOPEN` | The current one | `FileReopen` | None |
| Re-Open as SJIS | `F_FILE_REOPEN_SJIS` | Shift_JIS | `FileReopenSJIS` | `Ctrl+Alt+F12` |
| Re-Open as JIS | `F_FILE_REOPEN_JIS` | JIS | `FileReopenJIS` | `Ctrl+Alt+F11` |
| Re-Open as EUC | `F_FILE_REOPEN_EUC` | EUC-JP | `FileReopenEUC` | `Ctrl+Alt+F10` |
| Re-Open as Latin1 | `F_FILE_REOPEN_LATIN1` | Latin1 | `FileReopenLatin1` | None |
| Re-Open as UTF-16 | `F_FILE_REOPEN_UNICODE` | UTF-16LE | `FileReopenUNICODE` | `Ctrl+Alt+F9` |
| Re-Open as UTF-16 BE | `F_FILE_REOPEN_UNICODEBE` | UTF-16BE | `FileReopenUNICODEBE` | None |
| Re-Open as UTF-8 | `F_FILE_REOPEN_UTF8` | UTF-8 | `FileReopenUTF8` | `Ctrl+Alt+F8` |
| Re-Open as CESU-8 | `F_FILE_REOPEN_CESU8` | CESU-8 | `FileReopenCESU8` | None |
| Re-Open as UTF-7 | `F_FILE_REOPEN_UTF7` | UTF-7 | `FileReopenUTF7` | `Ctrl+Alt+F7` |

Each macro takes one argument. If it is not 0, you are not asked about changes.

## Behavior

1. If the document has changes and the file is on the disk, you are asked "This file has been changed. Reloading will cause the changes to be lost. Is this OK?". Choose **Reload** or **Cancel**. If the argument of the macro is not 0, this is not asked
2. The file is read again with the chosen encoding (**Re-Open** uses the current one)
3. The cursor stays at its position

### When the document has no file

For a document without a name, or a document whose file is not on the disk, there is nothing to read again. Only the encoding changes.

## When to use it

When the text is garbled, choose the correct encoding and read the file again. Also use it when you want a different encoding from the one that was detected.

## Differences from SAKURA Editor

The behavior is the same as in SAKURA Editor.

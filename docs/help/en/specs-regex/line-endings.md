<!-- ja: fab380ecabd30370 -->
# Line Endings

The characters that MATSU Editor reads as line breaks, and the rules for writing them.

## Kinds of line endings

| Kind | Characters | Shown in File Type Settings |
|---|---|---|
| CR+LF | CR LF | CR+LF |
| LF | LF | LF (UNIX) |
| CR | CR | CR (Mac) |
| NEL | U+0085 | NEL |
| LS | U+2028 | LS |
| PS | U+2029 | PS |

## Reading

- Each line has its own line break. Even when one file has different kinds of line endings, it is read as it is and can be written back as it is.
- When LF comes directly after CR, it is one line break, CR LF.
- Which kinds are read as line breaks depends on the encoding. NEL, LS and PS are line breaks only when **Enable the line endings NEL, PS and LS** in Common Settings is on. When it is off (the default), they are normal characters in every encoding. The table below is for when it is on.

| Encoding | Read as line breaks |
|---|---|
| UTF-8, CESU-8 | CR LF, LF, CR, NEL, LS, PS |
| UTF-16, UTF-32 (LE and BE) | CR LF, LF, CR, NEL, LS, PS |
| Shift_JIS, EUC-JP, JIS, UTF-7, Latin1, code pages | Only CR LF, LF, CR |

- In byte-based encodings such as Shift_JIS, NEL, LS and PS cannot be written as line breaks (SAKURA Editor writes `?`). In UTF-7, they are inside Base64, so they are not read as line breaks.

## Line ending of new lines

- When a file is opened and its first line has a line break, that kind becomes the kind of the line breaks that you type.
- When the first line has no line break (an empty file and so on), it is the default line ending of File Type Settings if the file was read in the default encoding, and otherwise the line ending of the OS.
- The line ending of a new document is set with **Line Ending** in **Default Encoding** on the **Window** page of File Type Settings. Without a setting, it is CR+LF on Windows and LF on macOS and Linux. SAKURA Editor always has CR+LF (a difference that the user decided in ADR-0010).

## Saving

- Normal saving does not change the line breaks.
- With **Save As**, you can write all line breaks as one kind. The document itself does not change; they are changed when the file is written. The line ending that you chose is kept for later saves. Line breaks that you type or paste afterwards are also written as this kind. SAKURA Editor rewrites the document and records it for undo.
- When you save while the kinds of line endings are mixed, you may be asked whether to make them the same. Turn this on or off with **Warn about mixed line endings when saving** in File Type Settings.

## Relation to searching

A regex is matched against the text of a line followed by the line break of that line. `$` also matches before CR LF ([How Search Works, and Its Limits](search-rules.md)).

<!-- ja: 7598ec1aa03dc244 -->
# Convert Functions

These functions change the selected text into another form in place. They convert upper and lower case, full-width and half-width, and tabs and spaces, repair text that was read with the wrong encoding, and convert URLs, HTML and Base64.

## Common behavior of the convert functions

- Without a selection, they do nothing. They do not beep either.
- With a box selection, the part of each line inside the box is converted, line by line. Lines without characters stay as they are. After the conversion, the box selection is cleared and the cursor goes to the top left of the box. The converted text is not selected.
- With a selection that is not a box, the converted text is selected afterwards. The starting point of the selection does not change, and the cursor is at the end of the new text. This is also so when you made the selection backward.
- If the conversion gives the same text, the document is not changed (and no undo step is made). SAKURA Editor replaces the text with the same text.
- In a document in View Mode, the document is not changed, and it beeps.
- They have no arguments.

## Upper and lower case, full-width and half-width, tabs

The conversion of upper and lower case changes only a fixed range of characters, the same as in SAKURA Editor. It does not use the case rules of Unicode. The range is ASCII, the full-width Latin letters, the Greek letters, the Cyrillic letters, and a part of the Latin supplements and extensions. Characters outside the range (and outside the BMP) stay as they are. The length of the text does not change.

The conversion of tabs and spaces is calculated from the display column of the start of the selection and the tab width of the layout. Of the characters other than tabs and spaces, full-width ones count as 2 columns and the others as 1 column. Line breaks do not change, and after a line break the count goes back to column 0.

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `ToLower` | None | None | Makes the selection lower case | Yes | None recorded |
| `ToUpper` | None | None | Makes the selection upper case | Yes | None recorded |
| `ToHankaku` | None | None | Makes all characters half-width that can be half-width (Latin letters, digits, symbols, hiragana, katakana; the last two are Japanese letters) | Yes | None recorded |
| `ToHankata` | None | None | Changes full-width katakana (and the symbols of kana) to half-width katakana | Yes | None recorded |
| `ToZenEi` | None | None | Makes half-width Latin letters, digits and symbols full-width (also spaces) | Yes | None recorded |
| `ToHanEi` | None | None | Makes full-width Latin letters, digits and symbols half-width | Yes | None recorded |
| `ToZenKata` | None | None | Changes half-width katakana, hiragana, Latin letters, digits and symbols to full-width katakana and full-width characters | Yes | None recorded |
| `ToZenHira` | None | None | Changes half-width katakana, katakana, Latin letters, digits and symbols to full-width hiragana and full-width characters | Yes | None recorded |
| `HanKataToZenKata` | None | None | Changes half-width katakana to full-width katakana. Other characters do not change. | Yes | None recorded |
| `HanKataToZenHira` | None | None | Changes half-width katakana to full-width hiragana. Other characters do not change. | Yes | None recorded |
| `TABToSPACE` | None | None | Changes each tab to as many spaces as reach the next tab stop | Yes | None recorded |
| `SPACEToTAB` | None | None | Replaces runs of spaces with tabs where they reach a tab stop | Yes | None recorded |

## URL, HTML and Base64 (only in MATSU Editor)

SAKURA Editor does not have these functions. They convert the selected text as a sequence of UTF-8 bytes. Line breaks in the text are converted like other characters, and come back unchanged when you convert the text back. When `DecodeUrl` and `DecodeBase64` get a text that they cannot read, they do not change it and beep. `UnescapeHtml` never fails (see the table below).

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `EncodeUrl` | None | None | Percent-encodes the selection. Everything except the "unreserved characters" of RFC 3986 becomes `%` and hexadecimal digits. | Yes | SAKURA Editor does not have it |
| `DecodeUrl` | None | None | Changes percent sequences back to the characters. The bytes are read as UTF-8. | Yes | SAKURA Editor does not have it |
| `EscapeHtml` | None | None | Changes `& < > " '` to character references | Yes | SAKURA Editor does not have it |
| `UnescapeHtml` | None | None | Changes character references (`&amp; &lt; &gt; &quot; &apos;` and numeric ones) back to characters. Unknown names (such as `&nbsp;`), references without `;`, and numbers that are not a character stay as they are. It does not beep. | Yes | SAKURA Editor does not have it |
| `EncodeBase64` | None | None | Changes the selection (its UTF-8 bytes) to Base64 | Yes | SAKURA Editor does not have it |
| `DecodeBase64` | None | None | Decodes the Base64 of the selection, reads the bytes as UTF-8, and makes them text | Yes | SAKURA Editor does not have it |

## Repairing text read with the wrong encoding

These functions of SAKURA Editor are for repairing text that was read with the wrong encoding. The text of the document is first written back as Shift_JIS bytes (which gives the bytes of the file, if it was read as Shift_JIS). Then one of these two things happens.

- The functions "XXX to SJIS" read these bytes again with the encoding before `toSJIS`, and replace the text.
- The functions "SJIS to XXX" write the text in the encoding XXX, and replace the text with these bytes read as Shift_JIS.

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `AutoToSJIS` | None | None | Detects the encoding automatically and reads the text again | Yes | When the result of the detection is none of ISO-2022-JP, EUC-JP, UTF-16, UTF-16BE, UTF-8 and UTF-7 (for example Shift_JIS), the conversion fails: the text does not change, and it beeps. SAKURA Editor shows a message that an error occurred in the conversion, and replaces the text with itself. The default of the detection is UTF-8 (as in SAKURA Editor), and the settings of the document type for the detection are used. |
| `JIStoSJIS` | None | None | Reads the text again as ISO-2022-JP (e-mail) bytes. MIME encoded words (`=?ISO-2022-JP?B?...?=`) are decoded too. | Yes | None recorded |
| `EUCtoSJIS` | None | None | Reads the text again as EUC-JP | Yes | None recorded |
| `CodeCnvUNICODEtoSJIS` | None | None | Reads the text again as UTF-16LE | Yes | None recorded |
| `CodeCnvUNICODEBEtoSJIS` | None | None | Reads the text again as UTF-16BE | Yes | None recorded |
| `UTF8toSJIS` | None | None | Reads the text again as UTF-8 | Yes | None recorded |
| `UTF7toSJIS` | None | None | Reads the text again as UTF-7 | Yes | None recorded |
| `SJIStoJIS` | None | None | Writes the selection as JIS (ISO-2022-JP), and shows the bytes as Shift_JIS text | Yes | None recorded |
| `SJIStoEUC` | None | None | Writes the selection as EUC-JP, and shows the bytes as Shift_JIS text | Yes | None recorded |
| `SJIStoUTF8` | None | None | Writes the selection as UTF-8, and shows the bytes as Shift_JIS text | Yes | None recorded |
| `SJIStoUTF7` | None | None | Writes the selection as UTF-7, and shows the bytes as Shift_JIS text | Yes | None recorded |

## Decoding and saving to a file

These functions decode the selected text and save the bytes to a file. They do not change the selection.

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `Base64Decode` | None | None | Decodes the selection as Base64 and saves the bytes. Without a selection, or if it cannot be read as Base64, does nothing. Otherwise the save dialog asks where to save. The file name starts empty. | No | With a box selection, it does nothing yet |
| `Uudecode` | None | None | Decodes the selection as uuencode and saves the bytes. Without a selection, or if it cannot be read as uuencode, does nothing. Otherwise the save dialog asks where to save. The file name starts as the name in the `begin` line. | No | With a box selection, it does nothing yet |

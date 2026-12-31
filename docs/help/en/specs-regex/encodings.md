<!-- ja: d1d0069483be34e2 -->
<!-- not a name: 番号 -->
# Encodings

The encodings that MATSU Editor can read and write, auto-detection, the BOM, and how bytes that cannot be read are treated.

## Encodings that can be read and written

These are the 9 encodings of SAKURA Editor, plus UTF-32 and some of the code pages of Windows.

| Encoding | Number in SAKURA Editor | BOM | With BOM by default | Can be the default encoding |
|---|---|---|---|---|
| Shift_JIS (CP932) | 0 | None | - | Yes |
| JIS (ISO-2022-JP) | 1 | None | - | No |
| EUC-JP | 2 | None | - | Yes |
| UTF-16LE | 3 | Yes | Yes | Yes |
| UTF-8 | 4 | Yes | No | Yes |
| UTF-7 | 5 | Yes (`+/v8-`) | No | No |
| UTF-16BE | 6 | Yes | Yes | Yes |
| CESU-8 | 7 | Yes | No | Yes |
| Latin1 (Windows-1252) | 8 | None | - | Yes |
| UTF-32LE, UTF-32BE | 12000, 12001 | Yes | No | Yes |
| Code pages (936, 949, 950, 1251 and so on) | That number | None | - | Yes |

- The number is the value that is written to `eDefaultCodetype` and others in `matsu.ini`. It is the same as in SAKURA Editor.
- Code pages are read and written with the tables of `encoding_rs` (the Encoding Standard of WHATWG): 874, 1250 to 1258 (1252 is Latin1), 866, 20866, 21866, the ISO-8859 family around 28592 to 28599, 936 (GBK), 949, 950, 51949, 54936 (GB18030), 10000 and so on. For 28597 and 28599, the bytes and characters whose result differs from Windows are made the same as in Windows, with tables that were measured by having Windows convert all byte sequences and characters (`crates/matsu-core/src/encoding/winmap/`). For example, 28599 is the real ISO-8859-9 and not the windows-1254 of WHATWG, and 0x80 to 0x9F are control characters. When the table of MATSU Editor can read a byte that Windows cannot read (`A4`, `A5` and `AA` of 28597), reading and writing stay as they were, so that no byte is lost. The differences of the other code pages (936, 949, 950, 51949, 54936 and so on) have been measured but are not matched to Windows yet. Some of the differences are listed at the top of `crates/matsu-core/src/encoding/codepage.rs`. Code pages without a table, such as 437 and 850, cannot be used. The code pages of the system (`CODE_CPACP`, `CODE_CPOEM`) do not exist either.
- The conversion gives the same result on every OS. The API of Windows is not used.

## Auto-detection

When you open a file without giving an encoding, the first 32768 bytes are examined, and the encoding is decided in this order.

1. BOM (UTF-8, UTF-16BE, UTF-16LE; the BOM of UTF-7 is not used)
2. A declaration in the text: `encoding="..."` of XML, `coding: ...` in a comment in the first 2 lines, `<meta charset=...>`
3. UTF-16 without BOM: when only one of the two byte orders has line breaks, there are no invalid units, and a line has 200 bytes or less on average
4. Points: of Shift_JIS, ISO-2022-JP, EUC-JP, UTF-8, UTF-7, CESU-8 and Latin1, the one with the most points. The points are the number of bytes that only that encoding uses minus the invalid bytes. This holds only when the invalid bytes are less than 0.05% of the sample and there are points
5. When it is not decided (an empty file, only ASCII, many invalid bytes), the default encoding

- When UTF-8 and CESU-8 have the same points, it is UTF-8. With **Give Priority to CESU-8 at Auto-Detection** on, it is CESU-8.
- When the declaration names a Windows code page that MATSU Editor has, the file is read in that encoding. When a code page without a table is declared, the file is read in the default encoding.
- The DLL of `uchardet`, which SAKURA Editor uses first when it is there, does not exist in MATSU Editor.

## Default encoding, BOM and line ending

The defaults for new documents, and for files whose line ending or encoding is not decided, are set in **Default Encoding** on the **Window** page of File Type Settings (`eDefaultCodetype`, `bDefaultBom`, `eDefaultEoltype`). Without a setting, they are UTF-8, no BOM, and the line ending of the OS.

## Bytes that cannot be read and characters that cannot be written

- Bytes that are invalid in the encoding are kept, byte by byte, as substitute characters in a private use area (U+10FF00 to U+10FFFF), and saving turns them back into the original bytes. SAKURA Editor uses U+DC00 to U+DCFF, but the strings of MATSU Editor cannot hold that range. When a file has real characters from U+10FF00 to U+10FFFF, saving turns each of them into 1 byte (this is very rare).
- A surrogate without its pair in UTF-16 becomes 2 substitute characters. When the number of bytes is odd, the last byte is 1 substitute character.
- Before saving, the text is checked for characters that cannot be written in the encoding. If there are any, you are asked to choose **Continue saving**, **Don't save** or **Go to the place**. When you continue saving, the characters that cannot be written become `?` or a similar character (see the next item).
- In code pages (such as 1251 and 936) and in Shift_JIS, EUC, JIS and Latin1, a character that cannot be written may be written as the similar character that Windows replaces it with (full-width `ＡＢＣ` becomes `ABC`, U+3000 becomes a space in Latin1, and so on). This is because SAKURA Editor uses the conversion of Windows as it is. MATSU Editor gives the same result with tables that were measured by having Windows convert all characters (`crates/matsu-core/src/encoding/bestfit/`). Characters that are not in the tables become `?` as before.
  - In code pages, the characters that are replaced also count as characters that cannot be written, and you are told before saving (because SAKURA Editor reads the converted result back and compares it). Characters that are read back as the same character (such as U+0080 to U+009F of 28599) are not reported. Those whose written bytes are read back as another character are reported, such as `Œ` that becomes `O` in 28599 and `‘` that becomes `'` in 28597.
  - Of the characters that Windows cannot write, those for which the table of MATSU Editor writes a byte that Windows reads as another character (such as the euro sign U+20AC in 28599; 0x80 is U+0080 in Windows) become `?` and are reported.
  - In Shift_JIS, EUC, JIS and Latin1, the similar characters are written without a warning (SAKURA Editor does not warn either). However, in the Shift_JIS family, the characters that SAKURA Editor does not ask Windows about (U+3094 and most of U+00A0 to U+00FF) are `?` as before.

## BOM

- When a file is read, the BOM is taken off the text and remembered. When a file is saved, the BOM is written only in an encoding that can have one and only when it is set to be written.
- Files in encodings where earlier bytes change the meaning, such as JIS and UTF-7, are read as a whole and converted. They cannot be read in ranges.

## Differences from SAKURA Editor

- The differences are: the range of the substitute characters, that the best fit of Windows is only what is in the tables measured on Windows, details of how broken data in UTF-7 and JIS is treated, that there is no `uchardet`, and that the code pages are limited to those of `encoding_rs`. The reasons are written one by one under "Differences from Sakura" in `crates/matsu-core/src/encoding/mod.rs`.

<!-- ja: c2f998fb099f696f -->
# How Encoding Conversion Works

The functions in **Convert** → **Change Encoding** do not change the encoding of the file. They are for **turning garbled text into the original characters** (and they can do the reverse).

## What happens

Suppose that you open a UTF-8 file with the text "日本" (Japan) as Shift_JIS. The bytes are the same, but they are read in another way, so characters like `譌･譛ｬ` appear. This is how the text looks when it is read as Shift_JIS.

Now select this text and run **UTF-8→SJIS Code**. MATSU Editor does the following:

1. It turns the selected text back into Shift_JIS bytes. Characters that Shift_JIS does not have become `?`
2. It reads these bytes again as UTF-8
3. It replaces the selection with the text read in this way

The functions named "xxx→SJIS" repair text that "was bytes of xxx" in this way. The functions named `SJIS→xxx` go in the other direction. They write the selected text as bytes of xxx and show these bytes as Shift_JIS characters.

## Reverse conversion

"xxx→SJIS" and "SJIS→xxx" are conversions in opposite directions. However, the reverse conversion does not always give the original bytes back. For example:

- UTF-7→SJIS turns `+AEE-` into `A`. If you then run SJIS→UTF-7, `A` is written as it is and does not turn back into `+AEE-`
- Headers of e-mail that were decoded with E-Mail (JIS→SJIS) do not return to the form `=?ISO-2022-JP?B?...?=`
- Sequences that cannot be read as UTF-7 (such as unpaired surrogates) become U+FFFD

Bytes that cannot be read as xxx are kept as stand-in characters (SAKURA Editor keeps them in another range of characters).

## Common behavior

In addition to the [common behavior of the conversions](index.md#common-behavior), the following holds:

- Only the selected text changes. The encoding and the BOM setting of the document do not change
- To open the document again in another encoding, use the functions in the **File** menu
- A box selection is converted line by line

## List of functions

| Menu | Direction | Page |
|---|---|---|
| Automatic → SJIS Code | Detects and repairs | [Automatic → SJIS Code](code-auto.md) |
| E-Mail (JIS→SJIS) Code | Repairs ISO-2022-JP | [E-Mail (JIS→SJIS) Code](code-email.md) |
| EUC→SJIS Code | Repairs EUC-JP | [EUC→SJIS Code](code-euc.md) |
| UTF-16→SJIS Code | Repairs UTF-16 | [UTF-16→SJIS Code](code-utf16.md) |
| UTF-16 BE→SJIS Code | Repairs UTF-16BE | [UTF-16 BE→SJIS Code](code-utf16be.md) |
| UTF-8→SJIS Code | Repairs UTF-8 | [UTF-8→SJIS Code](code-utf8.md) |
| UTF-7→SJIS Code | Repairs UTF-7 | [UTF-7→SJIS Code](code-utf7.md) |
| SJIS→JIS Code | Writes JIS | [SJIS→JIS Code](code-sjis-jis.md) |
| SJIS→EUC Code | Writes EUC-JP | [SJIS→EUC Code](code-sjis-euc.md) |
| SJIS→UTF-8 Code | Writes UTF-8 | [SJIS→UTF-8 Code](code-sjis-utf8.md) |
| SJIS→UTF-7 Code | Writes UTF-7 | [SJIS→UTF-7 Code](code-sjis-utf7.md) |
| Base64 Decode and Save | Writes to a file | [Base64 Decode and Save](base64-decode-save.md) |
| uudecode and Save | Writes to a file | [uudecode and Save](uudecode-save.md) |

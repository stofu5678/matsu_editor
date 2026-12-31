<!-- ja: 9080e4c18cde2aea -->
# Commands: Convert

This chapter describes the functions in the **Convert** menu. They change the selected text into another form in place: upper case and lower case, full-width and half-width, hiragana and katakana (the two sets of Japanese syllable letters), tabs and spaces, and the repair of text read in the wrong encoding.

## Common behavior

The functions of this chapter (including the 6 that only MATSU Editor has, such as **URL Encode** in **Convert**) work as follows.

- **Target**: The selected text. When nothing is selected, nothing happens (not even a sound). The menu item is grayed out.
- **What stays selected**: After the conversion, the whole converted text stays selected. The cursor is at its end, even if you made the selection backward.
- **Box selection**: The text inside the box is converted line by line. After the conversion, the selection is cleared, and the cursor moves to the top left of the box. Lines without text in the box stay as they are.
- **Line breaks**: Line breaks in the selected range (CR, LF, CRLF) are passed to the conversion as they are.
- **Undo**: When the result of the conversion is the same as the original, the document is not changed, and no undo step is added (SAKURA Editor replaces the text with the same text).
- **View Mode**: The functions that change the document are grayed out. Running one only plays a warning sound, and nothing changes.
- **Key macros**: All functions are recorded except **Base64 Decode and Save** and **uudecode and Save**.

## List of functions

### Upper case and lower case

| Menu | Function name | Macro | Default key | Page |
|---|---|---|---|---|
| Lower Case | `F_TOLOWER` | `ToLower` | `Ctrl+F6`, `Ctrl+Alt+L` | [Lower Case](to-lower.md) |
| Upper Case | `F_TOUPPER` | `ToUpper` | `Ctrl+F7`, `Ctrl+Alt+Shift+L` | [Upper Case](to-upper.md) |

### Full-width and half-width, hiragana and katakana

| Menu | Function name | Macro | Default key | Page |
|---|---|---|---|---|
| Full-Width → Half-Width | `F_TOHANKAKU` | `ToHankaku` | `Ctrl+F8` | [Full-Width → Half-Width](to-hankaku.md) |
| Half-Width + Hiragana → Full-Width/Katakana | `F_TOZENKAKUKATA` | `ToZenKata` | `Ctrl+F9` | [Half-Width + Hiragana → Full-Width/Katakana](to-zenkaku-kata.md) |
| Half-Width + Katakana → Full-Width/Hiragana | `F_TOZENKAKUHIRA` | `ToZenHira` | `Ctrl+F10` | [Half-Width + Katakana → Full-Width/Hiragana](to-zenkaku-hira.md) |
| Full-Width Alphanumeric → Half-Width Alphanumeric | `F_TOHANEI` | `ToHanEi` | None | [Full-Width Alphanumeric → Half-Width Alphanumeric](to-hankaku-eisu.md) |
| Half-Width Alphanumeric → Full-Width Alphanumeric | `F_TOZENEI` | `ToZenEi` | None | [Half-Width Alphanumeric → Full-Width Alphanumeric](to-zenkaku-eisu.md) |
| Full-Width Katakana → Half-Width Katakana | `F_TOHANKATA` | `ToHankata` | None | [Full-Width Katakana → Half-Width Katakana](to-hankaku-kata.md) |
| Half-Width Katakana → Full-Width Katakana | `F_HANKATATOZENKATA` | `HanKataToZenKata` | `Ctrl+F11` | [Half-Width Katakana → Full-Width Katakana](hankata-to-zenkata.md) |
| Half-Width Katakana → Full-Width Hiragana | `F_HANKATATOZENHIRA` | `HanKataToZenHira` | `Ctrl+F12` | [Half-Width Katakana → Full-Width Hiragana](hankata-to-zenhira.md) |

### Tabs and spaces

| Menu | Function name | Macro | Default key | Page |
|---|---|---|---|---|
| TAB→Spaces | `F_TABTOSPACE` | `TABToSPACE` | `Ctrl+Alt+F5` | [TAB→Spaces](tab-to-space.md) |
| Spaces→TAB | `F_SPACETOTAB` | `SPACEToTAB` | `Ctrl+Alt+Shift+F5` | [Spaces→TAB](space-to-tab.md) |

### URL, HTML and Base64 (only in MATSU Editor)

SAKURA Editor does not have these 6 functions. They are described in "Encoding and Decoding" in the chapter "Features Only in MATSU Editor".

| Menu | Function name | Macro |
|---|---|---|
| URL Encode | `F_URL_ENCODE` | `EncodeUrl` |
| URL Decode | `F_URL_DECODE` | `DecodeUrl` |
| HTML Escape | `F_HTML_ESCAPE` | `EscapeHtml` |
| HTML Unescape | `F_HTML_UNESCAPE` | `UnescapeHtml` |
| Base64 Encode | `F_BASE64_ENCODE` | `EncodeBase64` |
| Base64 Decode | `F_BASE64_DECODE_TEXT` | `DecodeBase64` |

### Encoding conversion

These functions are in **Convert** → **Change Encoding**. [How Encoding Conversion Works](code-basics.md) explains the idea.

| Menu | Function name | Macro | Default key | Page |
|---|---|---|---|---|
| Automatic → SJIS Code | `F_CODECNV_AUTO2SJIS` | `AutoToSJIS` | `Alt+F12` | [Automatic → SJIS Code](code-auto.md) |
| E-Mail (JIS→SJIS) Code | `F_CODECNV_EMAIL` | `JIStoSJIS` | `Alt+F11` | [E-Mail (JIS→SJIS) Code](code-email.md) |
| EUC→SJIS Code | `F_CODECNV_EUC2SJIS` | `EUCtoSJIS` | `Alt+F10` | [EUC→SJIS Code](code-euc.md) |
| UTF-16→SJIS Code | `F_CODECNV_UNICODE2SJIS` | `CodeCnvUNICODEtoSJIS` | `Alt+F9` | [UTF-16→SJIS Code](code-utf16.md) |
| UTF-16 BE→SJIS Code | `F_CODECNV_UNICODEBE2SJIS` | `CodeCnvUNICODEBEtoSJIS` | None | [UTF-16 BE→SJIS Code](code-utf16be.md) |
| UTF-8→SJIS Code | `F_CODECNV_UTF82SJIS` | `UTF8toSJIS` | `Alt+F8` | [UTF-8→SJIS Code](code-utf8.md) |
| UTF-7→SJIS Code | `F_CODECNV_UTF72SJIS` | `UTF7toSJIS` | `Alt+F7` | [UTF-7→SJIS Code](code-utf7.md) |
| SJIS→JIS Code | `F_CODECNV_SJIS2JIS` | `SJIStoJIS` | `Alt+Shift+F11` | [SJIS→JIS Code](code-sjis-jis.md) |
| SJIS→EUC Code | `F_CODECNV_SJIS2EUC` | `SJIStoEUC` | `Alt+Shift+F10` | [SJIS→EUC Code](code-sjis-euc.md) |
| SJIS→UTF-8 Code | `F_CODECNV_SJIS2UTF8` | `SJIStoUTF8` | `Alt+Shift+F8` | [SJIS→UTF-8 Code](code-sjis-utf8.md) |
| SJIS→UTF-7 Code | `F_CODECNV_SJIS2UTF7` | `SJIStoUTF7` | `Alt+Shift+F7` | [SJIS→UTF-7 Code](code-sjis-utf7.md) |
| Base64 Decode and Save | `F_BASE64DECODE` | `Base64Decode` | `Alt+F6` | [Base64 Decode and Save](base64-decode-save.md) |
| uudecode and Save | `F_UUDECODE` | `Uudecode` | `Alt+F5` | [uudecode and Save](uudecode-save.md) |

## Differences from SAKURA Editor

- A conversion whose result is the same as the original does not change the document and adds no undo step.
- MATSU Editor has its own implementations of the automatic detection and of the decoding of e-mail headers ([Automatic → SJIS Code](code-auto.md)).
- The width of full-width characters (used by the conversions of tabs and spaces) is an approximation based on the kind of the character.
- SAKURA Editor does not have the 6 functions from **URL Encode** to **Base64 Decode** in **Convert**.

<!-- ja: d0e99f4035394963 -->
# Encoding and Decoding

These functions convert the selected text to the URL, HTML or Base64 form, or convert it back. There are six functions.

## List of functions

They are in the **Convert** menu, as one group between separators below **Spaces→TAB**. They are also in the right-click menu. None of them has a default key.

| Menu | Function name | Macro | Behavior |
|---|---|---|---|
| URL Encode | `F_URL_ENCODE` | `EncodeUrl()` | Converts the text to a form that can be written in a URL (`%` and hexadecimal digits) |
| URL Decode | `F_URL_DECODE` | `DecodeUrl()` | Converts `%` and hexadecimal digits back to the original characters |
| HTML Escape | `F_HTML_ESCAPE` | `EscapeHtml()` | Converts characters with a special meaning in HTML to character references |
| HTML Unescape | `F_HTML_UNESCAPE` | `UnescapeHtml()` | Converts character references back to the original characters |
| Base64 Encode | `F_BASE64_ENCODE` | `EncodeBase64()` | Converts the text to Base64 |
| Base64 Decode | `F_BASE64_DECODE_TEXT` | `DecodeBase64()` | Converts Base64 back to the original text |

All of them are recorded in key macros.

## Common behavior

- The text of the selection is converted. If nothing is selected, nothing happens (there is no sound either).
- After the conversion, the converted text stays selected. With a box selection, the selection is cleared, and the cursor moves to the top left of the box.
- If the result is the same as the original, the document is not changed, and no undo step is added.
- The text is treated as UTF-8.
- Line breaks in the selection are converted like any other character.
- With a box selection, each line is converted on its own. Even if some lines cannot be decoded, the lines that can be are converted.

## URL

| Function | Behavior |
|---|---|
| URL Encode | Converts characters other than ASCII letters, digits and `-` `.` `_` `~` to `%` and two upper-case hexadecimal digits for each UTF-8 byte. A space becomes `%20`, not `+` |
| URL Decode | Converts `%` and two hexadecimal digits (upper or lower case) to bytes and reads them as UTF-8. `+` stays as it is |

Example:

```text
a b/日本    ->   a%20b%2F%E6%97%A5%E6%9C%AC
```

In the following cases, URL Decode changes nothing and makes a sound to tell you.

- There are no two hexadecimal digits after a `%` (such as `100%`)
- The result cannot be read as UTF-8

## HTML

| Function | Behavior |
|---|---|
| HTML Escape | Converts `&` `<` `>` `"` `'` to `&amp;` `&lt;` `&gt;` `&quot;` `&#39;`. Other characters stay as they are, including Japanese and line breaks |
| HTML Unescape | Converts back `&amp;` `&lt;` `&gt;` `&quot;` `&apos;` and numeric references (`&#39;`, `&#x27;`) |

HTML Unescape goes through the text once. `&amp;lt;` becomes `&lt;` and not `<`. Unknown names (such as `&nbsp;`), references without `;` and numbers that are not a character stay as they are. For this reason, this function never fails with a sound.

## Base64

| Function | Behavior |
|---|---|
| Base64 Encode | Writes the UTF-8 bytes with the standard characters (`A-Z a-z 0-9 + /`) and `=` at the end. The result is a single line without wrapping |
| Base64 Decode | Converts standard Base64 back to UTF-8 text |

Base64 Decode skips line breaks, spaces and tabs (because e-mail and PEM wrap the lines). It also reads text without the `=` at the end.

In the following cases, it changes nothing and makes a sound to tell you.

- There is a character that is not in the standard set (`-` and `_`, which are for URLs, cannot be read either)
- There is a `=` in the middle
- The length is not possible for Base64
- The result cannot be read as UTF-8

**Base64 Decode and Save** (`F_BASE64DECODE`) of SAKURA Editor is another function, which writes to a file. It is still there as it was. The macro of MATSU Editor is named `DecodeBase64` so that it does not clash with that one.

## Right-click menu

The six functions are also added to a right-click menu that was saved before (version 2 of the menu). They come after **Select All** as one group between separators. Their access keys are the digits 1 to 6.

## Differences from SAKURA Editor

SAKURA Editor does not have these functions. They are only in MATSU Editor.

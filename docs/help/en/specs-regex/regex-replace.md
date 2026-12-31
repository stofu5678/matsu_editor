<!-- ja: 6491101d86c8bed3 -->
# Writing the Replacement

This is what you can write in the replacement of **Replace** and **Grep Replace** when **Regex** is checked. How to write the search pattern is on the page [Regex Syntax](regex-syntax.md).

The replacement is built anew for each match. You can insert the contents of groups and change upper and lower case.

## Inserting groups

| Notation | Meaning |
|---|---|
| `$1` ... `$9`, `\1` ... `\9` | The text of the group with that number |
| `${1}` | The group with that number. Use it when digits follow (`${1}0`) |
| `$&`, `${0}` | The whole match |
| `$+` | Of the groups that took part in the match, the one with the highest number |
| `${name}`, `$+{name}`, `\k<name>`, `\k'name'` | The group with that name. When several have the same name, the one with the lowest number |
| `$-{name}[n]` | The n-th group with that name (0 is the first, `-1` is the last) |

- A group that did not take part in the match is an empty string.
- A number or a name that is not in the pattern is an empty string. Replacing goes on.
- A number with 2 or more digits (`\10`) is a group if the pattern has that many groups. If not, and it is 2 or 3 octal digits up to `\377`, it is that character. Otherwise it is an empty group.
- When `$` is followed by a character that cannot be read as a reference, `$` and that one character stay as text. `$$1` is the text `$$1`, and `$0` is the text `$0`. To write only `$`, write `\$`.
- When `${...}` starts with a digit, it has only digits up to `}` (`${1a}` is text). Otherwise, everything up to `}` is read as a name. Without `}`, it is text.

## Characters

| Notation | Meaning |
|---|---|
| `\t` `\n` `\r` `\b` `\f` `\a` `\e` | Tab, LF, CR, backspace, form feed, bell, ESC |
| `\0nn` | An octal character code (up to 3 digits including the `0`) |
| `\xHH` `\x{H...}` | A hexadecimal character code (up to 2 digits without braces, up to 8 digits with them; `\x{}` is U+0000) |
| `\o{n...}` | Octal digits in braces |
| `\cX` | A control character (`\c[` is ESC) |
| `\` and any other character | The character itself (`\\` `\$` `\/` and so on) |

- `\n` inserts LF and `\r\n` inserts CR LF, as they are. The line is split at that place (replacing `,` with `\n` makes 3 lines of `a,b,c`).
- `\v` is the character `v`.
- `\xHH` and octal codes are the character with that code point. They are not bytes, so `\xC3\xA9` is 2 characters. It is not `é`.

## Changing upper and lower case

| Notation | Meaning |
|---|---|
| `\u` `\l` | Makes the next character upper case, lower case |
| `\U` `\L` | Makes everything up to `\E` (or to the end if there is none) upper case, lower case |
| `\E` | Ends the effect of `\U` `\L` |
| `\Q` | Does nothing (it is skipped and does not quote) |

- Only the letters of ASCII are changed.
- The effect of `\U` and `\L` goes on through text, escapes and the contents of groups.
- `\u` and `\l` work on the next character that is written. An empty group does not use them up. Together with `\U` or `\L`, `\u` and `\l` win.

## Examples

| Pattern | Replacement | Original text | Result |
|---|---|---|---|
| `(\d+)年(\d+)月` | `$2/$1` | `2026年11月` | `11/2026` |
| `(?<k>\w+)=(?<v>\w+)` | `${v}=${k}` | `a=b` | `b=a` |
| `\b(\w)` | `\u$1` | `hello world` | `Hello World` |
| `(\w+)@(\w+)` | `\U$1\E at $2` | `ab@cd` | `AB at cd` |

## Errors and warnings

- A replacement that ends with a `\` that is not escaped cannot be used. The reason is the same as for a `\` at the end of a pattern (SAKURA Editor puts a separator after the pattern and the replacement and passes them to bregonig.dll).
- When the number or the name of a reference is not in the pattern, the result is an empty string and replacing goes on.

## Differences from SAKURA Editor

- Behavior that is not written in the manual of bregonig (`bregonig.html`) follows the results of running bregonig.dll 4.20 on Windows (measured on 2026-10-16).
- For values in the range of surrogates or greater than 0x10FFFF, such as `\x{D800}`, bregonig.dll writes a broken character. The strings of MATSU Editor cannot hold it, so nothing is written.
- When the n of `$-{name}[n]` is beyond the number of groups, bregonig.dll reads a place that it must not read (the results of the 32-bit and the 64-bit version differ). MATSU Editor makes it an empty string.
- When you write 20 or more digits in the number of a group, the number overflows in bregonig.dll and becomes another number. MATSU Editor stops at the upper limit.
- The source of bregonig is under the GPL or the Artistic License and cannot be used, so it was not read. The code for replacing in MATSU Editor was written independently of that source, with the manual and the results of running the real program (ADR-0006).

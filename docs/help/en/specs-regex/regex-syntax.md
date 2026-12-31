<!-- ja: d0b13f4d42e902f2 -->
# Regex Syntax

This is how to write a search pattern when **Regex** is checked in **Find**, **Replace**, **Grep** and so on. How to write the replacement is on the page [Writing the Replacement](regex-replace.md), and how matching works line by line is on the page [How Search Works, and Its Limits](search-rules.md).

## The engine

- The regex engine is Onigmo 6.2.0. Its source is included in `crates/matsu-regex/onigmo/`. The Unicode tables are version 12.1.
- The syntax is the Perl syntax of Onigmo with these 4 additions (`crates/matsu-regex/c/shim.c`).
  - `&&` in a character class (intersection)
  - `\g<name>` and `\g<number>` (subexpression calls)
  - Look-behind with alternatives of different lengths (`(?<=a|bc)`)
  - The absence operator `(?~...)`
- The aim is the same syntax as bregonig.dll, which SAKURA Editor uses. The option string (`i` `x` `a` `R` and so on) is built as in `CBregexp::MakePatternSub` of SAKURA Editor.
- Groups with a name and groups without one are both numbered in the order of their `(`.

## Case sensitivity settings

- When **Case Sensitive** is not checked (the default), the pattern is matched with `i`.
- `i` works not only for the English letters but also for full-width letters, Greek, Cyrillic and letters with accents. `ａ` and `Ａ` are treated as the same character.
- `(?i)` or `(?i:...)` in the pattern has the same effect. `(?-i)` turns it off again.
- **Match Whole Word** is not used with a regex. Write `\b` for a word boundary.

## Characters

| Notation | Meaning |
|---|---|
| `\t` `\r` `\n` `\f` `\a` `\e` | Tab, CR, LF, form feed, bell, ESC |
| `\012` | An octal character code (this example is LF) |
| `\o{101}` | Octal digits in braces |
| `\x41` | 2 hexadecimal digits |
| `\x{3042}` | Hexadecimal digits in braces (a code point) |
| `\cA` | A control character (Ctrl+A) |
| `\Q...\E` | Finds the characters between them as they are (nothing between `\Q` and `\E` is read as a special character) |
| `\` and a symbol | The symbol itself (`\.` `\*` `\\` `\(` and so on) |

- Combinations without a meaning, such as `\h` `\H` `\v` `\y` `\Y` `\N` `\E` (without `\Q`), find the character after the `\` itself. For example, `\h` finds the letter `h`. It is not the class of hexadecimal digits.
- `\<` and `\>` are also the characters `<` and `>` themselves. They do not mark the start and the end of a word.

## Character classes

| Notation | Meaning |
|---|---|
| `[abc]` `[a-z]` | One of the characters listed, one character in the range |
| `[^abc]` | One character other than these (also a line break character) |
| `[あ-ん]` | A range of Japanese characters is possible too |
| `[[:alpha:]]` `[[:digit:]]` `[[:graph:]]` `[[:word:]]` | Classes in the POSIX form. `[[:^digit:]]` is the negation |
| `[a-z&&[^aeiou]]` | Intersection (characters that are in both). Classes can be nested |
| `\d` `\D` | A digit (also full-width digits and digits of other scripts), anything else |
| `\w` `\W` | A character that makes up words (also Japanese characters), anything else |
| `\s` `\S` | White space (also the full-width space U+3000 and line break characters), anything else |
| `\p{Han}` `\p{Hiragana}` `\p{Katakana}` `\p{L}` `\p{Alnum}` | Unicode character properties (names of scripts and general categories) |
| `\p{^Han}` `\P{Han}` | A character without that property |

- `\d` `\w` `\s` and the classes in the POSIX form cover all of Unicode by default. With `(?a)`, they are limited to ASCII. `(?u)` goes back to Unicode.
- `.` is one character other than CR and LF. Even with `(?s)`, it does not match CR or LF (see [How Search Works, and Its Limits](search-rules.md)).

## Positions

| Notation | Meaning |
|---|---|
| `^` | Start of the line |
| `$` | End of the line (directly before the line break) |
| `\A` | Start of the line |
| `\b` `\B` | A word boundary, a place that is not a word boundary |
| `\G` | The position where the search started |
| `\K` | Removes what has matched so far from the result (`a\Kb` matches only the `b` in `ab`) |

- Do not use `\z` and `\Z`. The line break at the end of the line is part of what is matched, so `a\z` does not match a line with a line break, `a` + CR LF. Use `$` for the end of the line.
- In the one-pass replacement of **Replace All**, `\G` stays at the end of the match before. After an empty match was passed by moving 1 character forward, `\G` no longer matches.

## Repetition

| Notation | Meaning |
|---|---|
| `*` `+` `?` | 0 or more times, 1 or more times, 0 or 1 time |
| `{n}` `{n,}` `{n,m}` | n times, n or more times, n to m times |
| `*?` `+?` `??` `{n,m}?` | Repeats as few times as possible (lazy) |
| `*+` `++` `?+` `{n,m}+` | Repeats without going back (possessive) |

- `{,m}` (without the lower limit) is not a repetition and is searched for as text. Write `{0,m}`.

## Groups and references

| Notation | Meaning |
|---|---|
| `(...)` | A group with a number |
| `(?:...)` | A group without a number |
| `(?<name>...)` `(?P<name>...)` | A group with a name (it has a number too) |
| `(?>...)` | A group that does not go back (atomic group) |
| `(?i)` `(?i:...)` `(?x)` `(?a)` `(?u)` | Switch options. Turn them off with `-`, as in `(?-i)` |
| `(?#...)` | A comment |
| `\1` `\g{1}` `\g{-1}` | A back reference by number (`\g{-1}` is the group before) |
| `\k<name>` `(?P=name)` | A back reference by name |
| `\g<name>` `\g<1>` `(?1)` `(?&name)` `(?P>name)` | Uses the pattern inside the group once more at this place (a call) |

- Several groups may have the same name.
- A reference to a group that is defined later (`\1(a)`) is accepted as syntax but matches nothing. A reference to a number that does not exist (`(a)\2`) is an error.
- With `(?x)`, whitespace in the pattern and comments from `#` to the end of the line are ignored. However, as in SAKURA Editor, `.` and `$` are rewritten inside comments too.

## Look-ahead and look-behind

| Notation | Meaning |
|---|---|
| `(?=...)` `(?!...)` | Look-ahead, negative look-ahead |
| `(?<=...)` `(?<!...)` | Look-behind, negative look-behind |
| `(?~...)` | The absence operator. The longest match of a range that does not contain `...` |
| `(?(1)yes\|no)` `(?(<name>)yes\|no)` | A condition. `yes` if the group has matched, `no` if it has not |

- A look-behind can have alternatives of different lengths (`(?<=a|bc)d`). A repetition without a fixed length, such as `*`, is an error (`invalid pattern in look-behind`).
- A look-behind also sees the characters before the position where the search started.

## Other notation

| Notation | Meaning |
|---|---|
| `\R` | One line break as a unit (CR LF, LF, CR and so on) |
| `\X` | One character as you see it, with its combining characters |
| `a\|b` | a or b |

## What cannot be used, and quirks shared with SAKURA Editor

- `\<` `\>` (start and end of a word), `\h` (hexadecimal digit), `\v` and `{,m}` have no special meaning, as described above.
- `.` and `$` are replaced with other patterns before they are passed to the engine. Notation that is no longer valid when `$` is replaced, such as `(?<=$)`, is an error.
- A pattern that ends with a `\` that is not escaped is an error.

## Syntax errors

When a pattern has an error, a message box with the title "Regex Error" appears. Its text is "The given regex is incorrect." and "Details:", followed by the message of the engine in English. For example:

| Pattern | Message |
|---|---|
| `(` | `end pattern with unmatched parenthesis` |
| `)` | `unmatched close parenthesis` |
| `[a` | `premature end of char-class` |
| `*` | `target of repeat operator is not specified` |
| `\k<x>` (there is no group with the name `x`) | `undefined name <x> reference` |
| `(?<=a*)b` | `invalid pattern in look-behind` |
| `(a)\2` | `invalid backref number/name` |

## Differences from SAKURA Editor

- MATSU Editor follows the real bregonig.dll through its manual (`bregonig.html`) and the results of running it, without reading its source. The records of the compatibility measurements are in `crates/matsu-regex/tests/bregonig_compat.rs` and `tools/bregonig-compat/` (the results of running bregonig.dll 4.20 on Windows, and the tools for it).
- Onigmo has no way to stop a match in the middle ([How Search Works, and Its Limits](search-rules.md)).
- What is still to be checked for regex compatibility is written in [docs/sakura-gaps.md](https://github.com/stofu5678/matsu_editor/blob/main/docs/sakura-gaps.md) (details of matching several lines, updating the Unicode tables, and so on).

<!-- ja: 6fa7a31a03e67bfc -->
# How Search Works, and Its Limits

These are the rules for how Find, Replace and Grep read a document and look for matches. All of them follow the behavior of SAKURA Editor. How to use the **Find** dialog and the commands is in the chapter "Commands: Search".

## Searching line by line

- A search reads the document line by line and looks for matches in each line. A match never goes on into the next line.
- A regex gets the text of the line followed by the line break of that line. So a pattern can find the line break itself (`\r\n`, `[\r\n]+`, `\s`, `[^a]` and so on).
- A match that starts inside a line break is treated as a match that starts at the beginning of the line break. When only the `\r` of CR LF is matched, replacing also leaves the `\n` (the `\n` is never deleted with it).
- In a last line without a line break, a search does not start at the end of the line. Only the one-pass replacement of **Replace All** also looks for an empty match at the position after a line break (replacing `x*` with `-` makes `-a-b-` + LF + `-` of `ab` + LF).
- A search across lines does not exist yet (it is written in ADR-0006 as a future extension).
- A plain search (one without a regex) gets the text of the line without the line break.

## Previous, next, all

- Find the next one: the search goes on from the end of the match. After an empty match, it moves 1 character forward first, so that the same empty match is not found again and again.
- Find the previous one: the search goes from the start of the line and takes the last match that starts before the cursor. This is the way of SAKURA Editor to keep matches from overlapping.
- Find all: each line is searched to its end, moving on in the same way as when finding the next one.
- A long search runs in another thread and can be stopped between lines. The matching inside one line cannot be stopped in the middle.

## How `.` and `$` are rewritten

The engine takes only LF as the end of a line. So, as in SAKURA Editor, a pattern is rewritten as follows before it is passed to the engine (not inside a class and not inside `\Q...\E`).

| In the pattern | Rewritten as | Meaning |
|---|---|---|
| `.` | `[^\r\n]` | One character other than CR and LF |
| `$` | `(?<![\r\n])(?=\r\|$)` | End of the line (also before CR LF) |

- Because of this, `.` does not match CR or LF even with `(?s)`.
- When `$` is rewritten, it can no longer be written in a look-behind. `(?<=$)` is an error, as in SAKURA Editor.
- They are rewritten also in the comments of `(?#...)` and in the `#` comments of `(?x)`. This is the same as in SAKURA Editor.

## `\` at the end of a pattern

A pattern or a replacement that ends with a `\` that is not escaped is an error. `a\` is an error, `a\\` is correct, and `a\\\` is an error. SAKURA Editor puts a separator (U+FFFF) after the pattern and passes it to the engine, so the last `\` would cancel the separator. This was measured with bregonig.dll 4.20.

## Upper and lower case, whole words

- A regex search matches with `i` when **Case Sensitive** is not checked.
- A plain search that is not case sensitive compares the characters in lower case. Only characters of the Basic Multilingual Plane (BMP) are changed: ASCII, Latin, Greek, Cyrillic and full-width letters. Full-width and half-width are not treated as the same character (`Ａ` and `a` are different). Characters outside the BMP are not changed.
- **Match Whole Word** in a plain search splits the pattern into words and looks for places where any of them appears as one word in the line. `foo,bar` looks for `foo`, `,` and `bar` separately. Spaces, tabs and full-width spaces only separate the words.
- With a regex, **Match Whole Word** is not used. SAKURA Editor makes this check box gray.
- An empty pattern matches nothing.

## How replacing proceeds

- **Replace All** has two ways to proceed. The check box **'Replace All' repeats Replace** switches between them (off by default).
  - Off (one pass): a line is searched to its end in its state before replacing, and the matches found are replaced together. Look-behind and `\b` see the characters as they were before replacing.
  - On (repeated replace): one match is replaced, and the search goes on in the changed text. The characters that look-behind, `\b` and `\G` see change with each replacement.
- When the replacement has a line break, the line is split. When a replacement joins lines, the search goes on from the end of the new text.
- Replacing in a selection stops at the end of the selection. When a replacement moves the end of the selection, the new end is used.
- **Replace All** can be stopped in the middle. When you stop it, the document is not changed.
- What you can write in the replacement is on the page [Writing the Replacement](regex-replace.md).

## Limits

- There is no limit for the number of matches. The limit of the match stack of Onigmo is set to no limit in MATSU Editor.
- When a match ends with a failure of the engine, you get an error that says that the search failed (`the search failed: ...`). This is not the same as no match.
- The nesting of a pattern can be up to 4096 levels deep (the default of Onigmo). A deeper one is an error.
- The search history keeps up to 30 search conditions and up to 30 replacements. An entry must be shorter than 260 characters (in UTF-16 units). Of the conditions of Grep, there are 30 each for the files and the folders, and an entry is shorter than 512 characters (same units).
- To highlight the text that you searched for, the editor looks for it again each time it draws the screen. For this reason, it does not look for it in lines longer than 64 KiB (65536 bytes) (the same holds for the highlight of matching brackets). The search itself also works in long lines.

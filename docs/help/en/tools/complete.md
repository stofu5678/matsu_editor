<!-- ja: 18e5521b1c3dc562 -->
# Input Completion

Looks for candidates for the unfinished word before the cursor and shows them in a list. When you choose one, it replaces the unfinished word. You do not have to type long names again and again.

- Menu: Tool → Input Completion
- Default key: `Ctrl+Space`
- Function: `F_HOKAN`
- Macro name: `Complete`

## How to use it

1. Type the first part of a word, for example `Ap`.
2. Press `Ctrl+Space`.
3. The list of candidates opens below the start of the word. The first candidate is selected.
4. Choose a candidate and accept it. The unfinished `Ap` is replaced, for example with `apple`.

### When there is one candidate or none

| Number of candidates | Behavior |
|---|---|
| 0 | Shows nothing |
| 1 | Shows no list and replaces the word with the candidate at once |
| 2 or more | Shows the list |

When there is no word before the cursor (at the start of a line or right after a space), the status bar shows "There are no completions."

## Using the list

| Operation | Behavior |
|---|---|
| `↑` `↓` | Selects the candidate above or below. Stops at the ends (does not go around) |
| `PageUp` `PageDown` | Moves by 10 candidates |
| `Home` `End` | Selects the first or the last candidate |
| `Enter` | Accepts the selected candidate (on by default) |
| `→` | Accepts the selected candidate (on by default) |
| `Tab` | Accepts the selected candidate, but only when turned on in the settings (off by default) |
| `Esc` | Closes the list |
| Click | Selects a candidate |
| Double-click | Accepts a candidate |

The list shows 10 candidates at a time. Scroll to the others with the keys.

You can change which keys accept a candidate with **Candidate Selection Key** (`Enter`, `Tab`, `→`) on the **Support** page of the common settings. In `matsu.ini` they are `bHokanKey_RETURN`, `bHokanKey_TAB` and `bHokanKey_RIGHT`. By default `Enter` and `→` are on and `Tab` is off.

Keys that are not in the table above are typed into the document as usual.

### Narrowing the list while typing

When you type a character or press `Backspace` while the list is open, the list is narrowed to match the new word. The list closes when no candidate is left or the word is gone.

The list also closes when you run another command, click, or move the cursor.

### When you accept a candidate

The unfinished word is deleted and the candidate is inserted. One **Undo** takes this back. The candidate keeps its own uppercase and lowercase letters (when you type `Ap` and choose `apple`, the result is `apple`).

### Meaning from the keyword help

When the dictionaries of the keyword help have a meaning for the selected candidate, it is shown beside the list. The dictionaries are set on the **Keyword Help** page of the file type settings.

## Where the candidates come from

The candidates are collected in this order. The same word appears only once.

1. The lexicon file
2. Words in the document that you are editing
3. Highlighted keywords
4. Plugins

You set which of these are used, and how uppercase and lowercase are treated, **for each type of document** on the **Support** page of the file type settings (in the group **Input Completion**).

| Item | Key in `matsu.ini` | Meaning |
|---|---|---|
| Lexicon File | `szHokanFile` | A file of words to take candidates from. When empty, none is used |
| Candidates: In current file | `bUseHokanByFile` | Uses the words in the document as candidates |
| Candidates: From Keyword Set | `bUseHokanByKeyword` | Uses the highlighted keywords set for the type as candidates |
| Case Insensitive | `bHokanLoHiCase` | Treats uppercase and lowercase as the same when the beginning of a word is compared |
| Kind of input completion | `nHokanType` | Chooses the plugin that adds candidates: **None** or a plugin that can be used |

The items of the file type settings are described in the chapter "Commands: Options (File Type Settings) and Window".

### Lexicon file

- Write one word on each line.
- Lines that start with `;` are comments and do not become candidates.
- The encoding is UTF-8 when the file starts with a UTF-8 BOM, and Shift_JIS otherwise.
- Relative paths start from the folder of `matsu.ini`.
- A file that cannot be read counts as having no candidates.
- The file is not read again until its size or modification time changes.
- Each line becomes a candidate as it is. A word that is in the file twice appears twice (a word that is also in the document or in another source appears once).

### Words in the document

- The document is searched from its beginning, and the same word is taken once. There are up to 1024 words.
- The word at the cursor (the unfinished word itself) is not a candidate.
- Words are separated by the kinds of characters. Letters, digits and `_` form one word. Kanji, katakana and hiragana (Japanese letters) and so on are also separated where the kind changes. A word of hiragana only can be a candidate too. When hiragana follow characters of another kind (such as katakana), they are not part of that word. Only hiragana that follow kanji are part of the word (as its inflected ending).
- Symbols are not part of words. However, words that start with `$` `@` `#` `\` become candidates only when the unfinished word starts with the same symbol.
- Words of more than 1020 characters do not become candidates.

### Plugins

Plugins that have the `Complement` feature can add candidates. They are called once, when `F_HOKAN` runs and the list opens. They are not called again while the list is narrowed. A call can take up to 1 second. For details, see the chapter "Plugins and Scripting Languages".

## Key macros

Running `F_HOKAN` does not record a call of `Complete`. What is recorded is what happens when you accept a candidate: `WordDeleteToStart`, which deletes the unfinished word, and the inserted characters. No list is shown when the macro is played back. The inserted characters are recorded as if typed on the keyboard, so playing the macro back in overwrite mode overwrites the characters after the candidate (the completion itself does not delete the characters after it, even in overwrite mode).

## Differences from SAKURA Editor

- Candidates are not shown automatically as you type (automatic completion). They are shown only when you press `Ctrl+Space`.
- Typing while the list is open does not call the plugins again. The candidates collected at first are narrowed with the new word.
- While MATSU Editor waits for a plugin, it does not show the list when there are fewer than two candidates (so that the rules "nothing for none" and "accept at once for one" are applied after the results of the plugin have arrived).
- At the start of a line, the end of the previous line is not looked at. When the cursor is at the start of a line, there are no candidates.
- Characters are counted one by one, not in UTF-16 units. When uppercase and lowercase are not distinguished, each character is changed to lowercase before the comparison.

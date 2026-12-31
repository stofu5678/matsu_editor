<!-- ja: 2a82258a2421da82 -->
# Common Settings: Keyword Highlight

Edits the words to highlight in color, grouped in "sets". The keys are in the `[KeyWords]` section. Which set is used is decided in the file type settings.

When you press OK, `[KeyWords]` and the set numbers in the file type settings are written under the lock, and all windows use the new sets for their colors at once.

## Editing sets

| Part | Behavior |
|---|---|
| Choice of the set | Chooses the set to edit (`nCurrentKeyWordSetIdx`) |
| Enter a set name | The field for the name |
| Make Set | Makes a new set with the name in the field |
| Rename | Changes the name of the chosen set to the name in the field |
| Delete Set... | Deletes the chosen set |
| Match Case | Sets whether the set distinguishes uppercase and lowercase |

## Editing keywords

| Part | Behavior |
|---|---|
| List of keywords | The words of the chosen set, sorted according to the case rule of the set |
| Enter a keyword | The field for a word. Clicking a word in the list puts it into the field |
| Add, Edit, Del | Adds, replaces or deletes with the word in the field |
| Clean Up | Sorts the words and removes duplicates |
| Import, Export | Reads the chosen set from a `.kwd` file, or writes it to one |

## Limits

| Item | Limit |
|---|---|
| Number of sets | 100 |
| Name of a set | 32 characters (UTF-16 units) |
| One word | 63 characters (UTF-16 units) |
| Words in all sets together | 15000 |

## Differences from SAKURA Editor

- Names and words are entered in the two fields of the page, not in small dialogs. The buttons use the text of the fields
- After OK has written them to the file, the default sets of MATSU Editor (ADR-0017) can be edited and deleted like any other set

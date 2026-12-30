<!-- ja: c81e4ceb059bc3d4 -->
# File Type Settings: Keyword Help

These are the settings of the function that looks up the word under the cursor, or the selected text, in dictionary files and shows its meaning. Each type can have up to 20 dictionaries.

| Item | Key | Behavior |
|---|---|---|
| Use Keyword Help | `bUseKeyWordHelp` | Turns the function on and off. When off, the other parts of this page are gray |
| Dictionary File List | `KDct[00]` to `KDct[19]` | List of the dictionaries. The ones higher up have priority |
| Search other dictionaries too | `bUseKeyHelpAllSearch` | The dictionaries after the one where the word was found are searched too |
| Also show keyword | `bUseKeyHelpKeyDisp` | The first line of the text that is shown has the word that was looked up |
| Prefix search of selection | `bUseKeyHelpPrefix` | When the selected text is looked up, an entry of the dictionary that starts with it is a hit too |
| Right-Click Menu | `nKeyHelpRMenuShowType` | Where the meaning is shown in the right-click menu. **Hide** (0), **Show at Top** (1), **Show at Bottom** (2). The initial value is **Show at Top** |

## List of the dictionaries

The list has three columns: **Dictionary File**, **Description** and **Use**. **Use** is ○ (used) or × (not used), and you change it by typing in the field below the list. The file has them in the form `KDct[NN]=use,description,path`.

The following buttons change the list (there is no **Add**).

| Button | Behavior |
|---|---|
| Top, Bottom | Move the selected row to the beginning or to the end of the list |
| Up, Down | Move the selected row up or down by one |
| Insert | Put the file in the field before the selected row |
| Update | Replace the selected row with the contents of the fields |
| Del | Delete the selected row |

**Insert** and **Update** check the following.

- A dictionary that is already in the list cannot be registered. You see the message "You have already registered this dictionary." The dictionary of the row that you update may stay the same.
- When the file cannot be opened, you see the message "Could not open the file." A relative path is read as a path from the folder of the settings file.
- The description of the dictionary is made from the first line of the file. Commas are replaced with `.`, and it has up to 49 characters. The first line is read as UTF-8 when the file is UTF-8 with a BOM, and as Shift_JIS when it has no BOM.
- A newly inserted dictionary is used (unless you wrote × in the field).
- When the list is full (20), you see the message "Cannot register any more dictionaries."

## Dictionary files

A dictionary is a text file. Each line is one entry.

- In the form `key1,key2 /// meaning`, " /// " (with a space before and after) separates the words and the meaning. You can write several keys, separated with commas.
- Lines that start with `;` are comments.
- Lines without the separator have no meaning.
- A word is compared with the keys without distinguishing uppercase and lowercase.

## How it works

- When text is selected, it is looked up as far as the end of its first line (up to 101 characters). When nothing is selected, the word at the cursor is looked up if **Auto-display Keyword Help** in the **Options** menu is on (`F_TOGGLE_KEY_SEARCH`, the same setting as looking up the word at the cursor in the dictionaries).
- When you leave the mouse still for 300 milliseconds, the meaning is shown near the mouse. It disappears when you move the mouse.
- The right-click menu has **Copy Keyword description to clipboard** and **Open keyword dictionary**, at the place set with **Right-Click Menu**.
- The meanings of the candidates of the input completion are shown beside the list of the candidates too.
- A word that was not found is not looked up again until the word or the settings of the type change.

## Importing and exporting the list

| Button | Behavior |
|---|---|
| Import | Reads a text file with a list of dictionaries and replaces the list. When there are lines that cannot be read, you are told how many after the import. When the file cannot be opened, you see the message "Could not open the file.", and nothing changes |
| Export | Writes the list to a text file. The suggested file name is `keyhelp.txt`. Rows without a file do not count as dictionaries |

With both, the settings file is not written until you press **OK**.

## Differences from SAKURA Editor

- **Use** in the list is a check box in each row in SAKURA Editor. In MATSU Editor it is a column with ○ and ×.
- The font of the hint is the one set on the **Support** page of Common Settings (`khlf`).

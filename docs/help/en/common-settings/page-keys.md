<!-- ja: 714b4802d24eead2 -->
# Common Settings: Key Assignment

Sets which key runs which function. The keys are in the `[KeyBind]` section.

## Parts of the screen

- **Category**, and the list of the functions of the category. The categories are the same as on the **Main Menu** page. The categories **One-liner** and **Generative AI** are only in MATSU Editor. **Generative AI** lists the 50 destinations (`F_AI_PROMPT_0` to `F_AI_PROMPT_49`), **Send with Instructions...** and **Generative AI Settings...**. The destinations are shown with their registered names
- The **Key** list, and the check boxes `Shift`, `Ctrl` and `Alt`
- The list of the keys assigned to the chosen function, and the function assigned to the chosen key

| Button | Behavior |
|---|---|
| Assign | Assigns the chosen function to the chosen key (with its modifier keys) |
| Release | Removes the assignment of the chosen key |
| Import, Export | Reads the assignments from a `.key` file, or writes them to one |

- Importing lays the lines of the file over the table of the page (the keys in the file get the functions of the file, and the other keys stay). Nothing is written to the settings file until you press OK
- When you press OK, the assignments are written under the lock, and the keys of all windows and the shortcuts shown in the menus change at once

## Differences from SAKURA Editor

- On macOS too, the page edits the same table as SAKURA Editor. The rules of MATSU Editor for macOS are laid over your lines when the key table is made
- `.key` files of the old format (version 2) and the mouse lines of version 3 cannot be read. They are refused
- The list of functions and the list of keys have no access keys (such as `(F)`)
- The category **Plugin** lists the commands of the enabled plugins

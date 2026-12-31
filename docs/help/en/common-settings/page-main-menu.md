<!-- ja: beef89452f960832 -->
# Common Settings: Main Menu

Edits the structure of the menu bar as a tree. The keys are in the `[MainMenu]` section.

## Parts of the screen

- The tree **Menu** on the left is the current menu. Choose a kind of function with **Category** on the right, and then a function from its list
- The categories are the 15 groups from **File related** to **Other**, then **External Macro**, **Custom Menu**, **Plugin** and **Special Function**, and **One-liner** and **Generative AI**, which are only in MATSU Editor. **Generative AI** lists the 50 destinations (`F_AI_PROMPT_0` to `F_AI_PROMPT_49`, shown with their registered names; a slot with nothing registered is "Send to generative AI n (Unregistered)"), **Send with Instructions...** (`F_AI_ASK`) and **Generative AI Settings...** (`F_AI_SETTINGS`). `F_AI_LOG_SHOW` is in **One-liner**. The list of the registered destinations (`F_AI_PROMPT_LIST`) is a special item, like the list of the one-liners (`F_ONELINER_LIST`), and is not in the lists of the categories

| Button | Behavior |
|---|---|
| Ins Bef., Ins Aft., Ins Bot. | Inserts the chosen function above the selected row of the tree, below it, or at the very end |
| New Node | Adds a node (submenu) |
| --- | Adds a separator |
| Delete | Deletes the selected row |
| Up, Down | Moves the row up or down |
| Right, Left | Moves the row one level deeper, or one level back |
| Expand All, Collapse All | Opens or closes all nodes of the tree |
| Always display Access Key in ( ) | Switches this on or off. It also works for other menus, such as the custom menus |
| Validate | Checks the menu for problems |
| Erase All | Empties the menu (asks first) |
| Load Default | Goes back to the default menu of SAKURA Editor (asks first) |
| Import, Export | Reads the menu from a file (`.ini`), or writes it to one |

- When **Always display Access Key in ( )** is off and the letter of the access key is in the name, `(F)` is not added and only the name is shown. You no longer see which letter is the key, but the key works the same
- An access key can also be a symbol such as `@` or `:`. Symbols that you type together with Shift work too when you enter that character
- Enter **Node name** and **Access key** in the fields, and give them to the selected row with the button **Set**
- Importing only replaces the tree of the page. Nothing is written to the settings file until you press OK

## When you press OK

- The menu is written to `matsu.ini`, and the menu bars of all windows (on macOS, the menu of the system) are made again at once
- When the tree is the same as the menu in the file, nothing is written
- A row whose function cannot be read (such as the name of a macro that does not exist) is shown as "(unknown)" with the text of the file, and OK keeps that text in the file
- When there are functions or separators at level 0 of the menu bar, they stay in the file but are not shown, because the menu bar of MATSU Editor has only menus

## Items only in MATSU Editor

**Tool** has two submenus that are only in MATSU Editor: **One-liner** (access key `O`) and **Generative AI** (`G`). **Generative AI** contains **Send as it is** (the list of the registered destinations), **Send with Instructions...**, a separator, **Show AI Log** and **Generative AI Settings...**.

- The list of the registered destinations is a special item (function `F_AI_PROMPT_LIST`, of the same kind as `F_ONELINER_LIST` of the one-liners) and is one row, **Registered Generative AI Destinations**, in the tree. When you open the menu, it lists the destinations. When there are none, "(None)" is shown in gray
- These items are added to a saved menu only once: the one-liners with version 5 and generative AI with version 6. Generative AI goes after the submenu **One-liner**. It is not added to a menu from which you deleted the special item of **One-liner**. When another item of **Tool** uses the access key `G`, it is added without a key. When you delete it afterward, it does not come back
- What the submenu contains is described in [Sending to Generative AI](../matsu-only/ai-send.md#menu)

## Differences from SAKURA Editor

- When the window opens, no row is selected
- In SAKURA Editor you edit access keys and node names by typing a key, by double-clicking or with F2. Here there are fields and buttons
- The file dialogs have no filter for the kind of file
- The category **Plugin** lists the commands of the enabled plugins

<!-- ja: c617ecd29dde0326 -->
# Common Settings: Toolbar

Chooses the buttons of the toolbar. The keys are in the `[Toolbar]` section (`nToolBarButtonNum`, `nTBB[000]` and so on), except that **Flat Button Style** is in the `[Common]` section.

## Parts of the screen

- Choose a kind of function with **Category**, and then the function for the button from its list (with icons). The categories are the same as on the **Main Menu** page (with **One-liner** and **Generative AI**, but the lists of these two are empty because they have no pictures for toolbar buttons)
- The category **External Macro** lists the 50 registered macros with their names
- The list on the right shows the current buttons of the toolbar. There can be up to 512 buttons

| Button | Behavior |
|---|---|
| Delete | Deletes the selected button |
| --- | Adds a separator |
| Ins | Inserts the function at the selected position |
| Add | Adds the function at the end |
| Up, Down | Moves the button up or down |
| Break | Inserts a place where the toolbar continues in the next row |

| Item | Key | Default | Behavior |
|---|---|---|---|
| Flat Button Style | `bToolBarIsFlat` | On | Buttons without a frame, which appears only while the pointer is over them. When off, the buttons always have a frame |

When you press OK, the settings are written under the lock of the file, and the toolbars of all windows change at once.

## Differences from SAKURA Editor

- The category **Plugin** lists the commands of the enabled plugins, and you can make buttons of them

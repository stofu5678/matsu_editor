<!-- ja: cc1e2dbd7c9a6025 -->
# Common Settings: Custom Menu

Sets what is in the 25 custom menus. The keys are in the `[CustMenu]` section, with names such as `szCMN[00]`.

The 25 menus are the right-click menu, menus 1 to 23, and the menu of the tabs (24).

## Parts of the screen

- Choose the menu to edit from the **Select** list. The **Select** button goes on to the next menu
- Set the name of the menu with the field **Menu Name** and the button **Set**
- **Display as Sub Menu** sets whether the menu is shown as a submenu
- Choose a function with **Category** and the list of functions, and put it into the list of menu items on the right. The categories are the same as on the **Main Menu** page. The categories **One-liner** and **Generative AI** are only in MATSU Editor. **Generative AI** lists the 50 destinations, **Send with Instructions...** and **Generative AI Settings...** (the destinations are shown with their registered names). The category **External Macro** lists the names of the registered macros
- To give an item an **Access key**, enter it in the field and press the button **Set**

| Button | Behavior |
|---|---|
| Del | Deletes the selected item |
| --- | Inserts a separator |
| Insert, Ins. Bot. | Inserts the function at the selected position, or at the end |
| Up, Down | Moves the item up or down |
| Import, Export | Reads the menus from a `.mnu` file, or writes them to one |

When you press OK, the menus are written under the lock, and the popup menus, the menu of the tabs, `F_CUSTMENU_n` and the list in the main menu change at once in all windows.

## Differences from SAKURA Editor

- When the window opens and when you choose a menu, no item is selected (SAKURA Editor selects the first item)
- Access keys are set with a field and a button (in SAKURA Editor you double-click an item, and a small dialog asks)
- The dialog for `.mnu` files has no filter for the kind of file
- The category **Plugin** lists the commands of the enabled plugins

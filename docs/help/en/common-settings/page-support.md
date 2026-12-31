<!-- ja: 7c7b7eb4bd45721d -->
# Common Settings: Support

Sets the keys that accept a completion, external help, and the font of the keyword help. The keys are in the `[Common]` section.

## Input Completion

| Item | Key | Default | Behavior |
|---|---|---|---|
| Candidate Selection Key: Enter | `bHokanKey_RETURN` | On | `Enter` accepts the candidate of the completion |
| Candidate Selection Key: Tab | `bHokanKey_TAB` | Off | `Tab` accepts it |
| Candidate Selection Key: Right Arrow | `bHokanKey_RIGHT` | On | `→` accepts it |

## External help

| Item | Key | Default | Behavior |
|---|---|---|---|
| External Help Settings | `szExtHelp` | Empty | File of the external help. `F_EXTHELP1` opens it |
| External HTML Help Settings | `szExtHtmlHelp` | Empty | File of the external HTML help. `F_EXTHTMLHELP` opens it |
| Don't open multiple viewers | `bHtmlHelpIsSingle` | On | Starts only one viewer for HTML help |

You can choose the file with the `...` button beside each field. On the **Support** page of the file type settings, you can also set other help files for each type.

## Keyword Help

| Item | Key | Behavior |
|---|---|---|
| Font... | `khlf`, `khps` | Chooses the font of the tooltip of the keyword help in the font dialog. The chosen font and size are shown beside the button. It is used after OK |

The keyword help is turned on and off with [Auto-display Keyword Help](menu-modes.md) in the **Options** menu.

## migemo settings

| Item | Key | State |
|---|---|---|
| Item | Key | Behavior |
|---|---|---|
| DLL | `szMigemoDll` | Where the library of Migemo (C/Migemo) is. Choose it with `...`. When empty, `migemo.dll` (`libmigemo.dylib` on macOS, `libmigemo.so` on Linux) is looked for in the folder of the settings file and in the folder of the program |
| Dict | `szMigemoDict` | Folder of the dictionary. Choose it with `...`. When empty, it is `dict` in the folder of the settings file. `utf-8/migemo-dict` below it is used |

The library and the dictionary do not come with MATSU Editor. You put them there yourself. Relative paths start from the folder of the settings file (for the DLL, the folder of the program is used when it is not there).

- The library is loaded with its full path. The current folder and `PATH` are not searched.
- On Windows, the library can be loaded only when it is for the same architecture as MATSU Editor (an ARM64 DLL for the ARM64 version, an x64 DLL for the x64 version).
- On Windows, the library takes the path of the dictionary in the system code page (CP932 on Japanese Windows). MATSU Editor converts the path to that code page. When the path has a character that the code page cannot write (such as an emoji), the dictionary is not read, and the status bar shows "The path of the MIGEMO dictionary has a character that the system code page cannot write."
- How to use it is in [Incremental Search](../search/incremental-search.md).

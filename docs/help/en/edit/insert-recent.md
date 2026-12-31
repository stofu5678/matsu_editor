<!-- ja: d60486ae4c0a924d -->
# Insert Recently Used File and Insert Recently Used Folder

Writes the paths of the recently used files (or folders) into the document.

| Function name | Menu | Macro | What is inserted |
|---|---|---|---|
| `F_INS_FILE_USED_RECENTLY` | Edit → Insert → Ins. Recently Used File | `InsertFileUsedRecently()` | The paths of the recently used files |
| `F_INS_FOLDER_USED_RECENTLY` | Edit → Insert → Ins. Recently Used Folder | `InsertFolderUsedRecently()` | The paths of the recently used folders |

Neither has a default key.

## Behavior

- The list shown in **Recently Used Files** (or **Recently Used Folders**) of the **File** menu is written, newest first, one on each line. Each line ends with the line ending of the document.
- The list is inserted at the cursor.

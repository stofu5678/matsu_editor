<!-- ja: dc32042e6362ddbf -->
<!-- not a name: 閉じて開く -->
# Common Settings: File

Sets exclusive control of files, watching for updates, saving, and what happens when files are opened. The keys are in the `[Common]` section unless another one is named.

## Exclusive File Control

| Item | Key | Default | Behavior |
|---|---|---|---|
| Exclusive | `nFileShareMode` | No Exclusive Mode | Choose **No Exclusive Mode**, **Deny Write Access Mode** or **Deny Read-Write Access Mode**. Keeps other programs from writing, or from reading and writing, the files that are open |
| Watch for updates | `bCheckFileTimeStamp` | On | When another program changes the file, MATSU Editor tells you and asks what to do. It can be chosen only when **Exclusive** is **No Exclusive Mode** |
| Autoload Delay | `nAutoloadDelay` | 0 | How many checks to wait before the file is read again automatically. It can be used only when **Watch for updates** is on |
| Forbid Editing when Detecting Read-Only | `bUneditableIfUnwritable` | On | Files that cannot be written are opened so that they cannot be edited |

When **Exclusive** is not **No Exclusive Mode**, updates are not watched for.

## File Saving

| Item | Key | Default | Behavior |
|---|---|---|---|
| Save even if there are no changes | `bEnableUnmodifiedOverwrite` | Off | Saving writes the file even when the document has not changed |
| Automatically save | One bit of `bBackUpType2_Opt1` | Off | Saves automatically at the interval that you set |
| Interval is every | `bBackUpType2_Opt3` | 5 minutes (1 to 35791) | Interval of the automatic saving. It can be used only when **Automatically save** is on |

Automatic saving is also described in "Automatic Saving" in the chapter "Features Only in MATSU Editor".

## Keeping unsaved documents (only in MATSU Editor)

The keys are in the `[MATSU]` section.

| Item | Key | Default | Behavior |
|---|---|---|---|
| Keep unsaved documents and restore them at the next start | `KeepUnsaved` | On | Keeps a copy of the documents that are not saved when MATSU Editor exits, and brings them back at the next start |
| Do not ask to save when exiting | `KeepUnsavedNoAsk` | Off | Can be used only when the item above is on |

## File list of Save As

What the list shows when the file type is **User setting**.

| Item | Key | Default |
|---|---|---|
| Display all file types for new file | `bNoFilterSaveNew` | On |
| Display all file types for saved file | `bNoFilterSaveFile` | On |

When on, the display of all files (`;*.*`) is added after the extensions of the type.

## File Opening

| Item | Key | Default | Behavior |
|---|---|---|---|
| Close existing file when a new one is dropped | `bDropFileAndClose` | Off | Dropping a file closes the current document and then opens the file. Only one file is used |
| Drop at most | `nDropFileNumMax` | 8 (1 to 99) | The most files that are opened at once. It can be used only when the item above is off |
| Restore cursor position on file open | `m_bRestoreCurPosition` | On | Puts the cursor where it was when the file was last closed |
| Restore bookmarks on file open | `m_bRestoreBookmarks` | On | Brings back the earlier bookmarks |
| Decode MIME headers on file open | `bAutoMIMEdecode` | Off | Decodes the MIME encoding in the headers of ISO-2022-JP files |
| Ask if the encoding differs from the last time | `bQueryIfCodeChange` | On | Asks when the encoding is not the one with which the file was opened before |
| Alert if file does not Exist | `bAlertIfFileNotExist` | Off | Shows a message when you try to open a file that does not exist |
| Alert if file is overly large | `bAlertIfLargeFile` | Off | Asks before a file of the size below or larger is opened |
| Size of the files to alert about (MB) | `nAlertFileSize` | 10 (1 to 2048) | Can be used only when the item above is on |
| Size of the files to read in parts (MB) | `nHugeFileSizeMB` | 256 (1 to 1000000) | Files of this size or larger are opened by reading them in parts (only in MATSU Editor; see the page "Huge Files") |

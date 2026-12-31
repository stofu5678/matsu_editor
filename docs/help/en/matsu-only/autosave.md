<!-- ja: f600c5420e9215af -->
# Automatic Saving

The content of unsaved documents is kept in another place, little by little. Even if MATSU Editor or the system stops suddenly, the documents come back at the next start.

MATSU Editor does this on its own. There is no command for it, only settings.

> **Automatically save** in **Common Settings**, which SAKURA Editor also has (it saves documents with a name over their files at a fixed interval), is a different feature. The feature on this page does not write to the original file.

## What is kept

- Documents that were never saved (untitled ones)
- Unsaved changes of documents with a name. This includes changing only the encoding or the BOM

The following are not kept.

- Documents without unsaved changes
- Windows with Grep results, and the Output Window
- Shell tabs ([Shell](shell.md))

The content of a document with a name is not written to the original file either. A copy is made in another place.

## When it is written

- When 2 seconds have passed since the last change
- While you keep typing, when 30 seconds have passed since the last write
- When the window is no longer in front, when it is closed, and when MATSU Editor exits

The writing is done in the background, so your typing is not held up. The copy is deleted when you save, when you close the document and answer **Don't save**, and when you undo all the changes so that the document is unchanged.

## Coming back at the next start

The next time MATSU Editor starts, it restores the kept documents without asking. The status bar shows "Brought back N unsaved documents of the last session."

- They come back in the windows, groups and order of tabs that they had before.
- A restored document is in the changed state. The number of an untitled document, the encoding, the BOM, the line ending, the file type, the cursor position, the first line in view and the bookmarks also come back.
- The undo history, the selection, the state of the search and the recording of a key macro do not come back. Undo starts from the point where the document was restored.
- If another program changed the original file after the copy was made, the status bar shows "For N of them the files on the disk have changed."
- A copy that could not be read is not restored. It is moved to the `rejected` folder, and the status bar tells you so. It is deleted after 30 days.

## The question when you exit

Normally, as in SAKURA Editor, you are asked whether to save when there are unsaved documents.

If you turn on **Do not ask to save when exiting** in the settings, you are not asked when you close the last window or when you exit all windows. The documents come back at the next start.

Even then, you are asked in the following cases.

- When you close a single tab
- When you close a window that is not the last one
- When there is a document whose copy could not be written

## Settings

They are on the **File** page of **Common Settings**. They are written to `[MATSU]` in `matsu.ini`.

| Item | Key | Default | Meaning |
|---|---|---|---|
| Keep unsaved documents and restore them at the next start | `KeepUnsaved` | On | Makes the copies and restores them |
| Do not ask to save when exiting | `KeepUnsavedNoAsk` | Off | See "The question when you exit" above. You can choose it only when the item above is on |
| (not on the screen) | `KeepUnsavedMaxMB` | 64 | Documents larger than this size (MiB) are not kept. 0 means no limit. To change it, edit the file directly |

When you turn off **Keep unsaved documents and restore them at the next start**, you are asked whether to delete or keep the copies that exist now. If you choose **Keep**, those copies are not used until you turn the setting on again.

## Large documents, and when it cannot be used

- No copy is made of a document over the limit. The status bar shows "Unsaved content is not kept, because it is too big.", and when you exit you are asked in the usual way whether to save.
- When another MATSU Editor uses the same settings folder, the second MATSU Editor does not use this feature. The status bar shows "Unsaved documents are not kept: another MATSU Editor uses the folder."
- The status bar also tells you when the folder for the copies cannot be used.

## Where the copies are, and safety

The copies are in the `unsaved` folder, in the same folder as `matsu.ini`. If you use several profiles with `-PROF`, each profile has its own.

- A copy is the plain text of what you typed. It is not encrypted. A password that you pasted into an untitled document is kept as it is too.
- On macOS and Linux, the folder is made so that only you can read it.
- Even after a copy is deleted, its content can remain on the disk or in backups of the system. The copies are not overwritten before they are deleted.
- With a portable MATSU Editor in a shared folder, other people may be able to read the copies.

## Differences from SAKURA Editor

SAKURA Editor has no feature that keeps unsaved documents and restores them. This feature is only in MATSU Editor. **Automatically save**, which comes from SAKURA Editor, still works as it did.

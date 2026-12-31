<!-- ja: b545db0357920609 -->
<!-- not a name: ↓ -->
# File Type List...

Shows the list of the types of documents. You can apply a type to the current document, add and reorder types, and export and import them as files.

| Item | Description |
|---|---|
| Menu | Options > File Type List... |
| Function name | `F_TYPE_LIST` |
| Default key | `Ctrl+4` |
| Macro | `TypeList` |
| Recorded in key macros | No |

## How to read the list

Each row is one type. A row has the form "name ( extensions )", and a type without extensions has only its name. When the dialog opens, the type of the current document is selected.

The keys are `↑` `↓` to select, `Enter` for **Settings**, and `Esc` to close. A double click on a row is **Temp Apply**.

## Buttons

| Button | Behavior |
|---|---|
| Temp Apply | Applies the selected type to the current document (see "Temp Apply" below) |
| Settings | Closes the list and opens the [File Type Settings](type-settings.md) of the selected type |
| Add | Adds a copy of "Default" at the end of the list. Its name is "Set N" and it has no extensions |
| Duplicate | Adds a copy of the selected type at the end of the list. The extensions are copied too, and a number is added to the name |
| Del | Deletes the selected type and moves the types after it forward by one. You are asked to confirm |
| ↑ ↓ | Swaps the selected type with the one before or the one after |
| Initialize | Puts the selected type back to its initial state |
| Import | Reads a type from a file |
| Export | Writes the selected type to a file |

The list stays open after you press a button, and the type that was made or moved is selected. A change is saved to the settings file at once and applied to all the windows. When another window has the list open, that list changes to the new contents too.

### Buttons that can be used

Some buttons cannot be used, depending on the selected type.

- "Default" (the first type) cannot be deleted or moved.
- **↑** can be used from the third type on (because no type can go before "Default").
- **↓** cannot be used for "Default" and for the last type.
- **Add** and **Duplicate** cannot be used once there are 60 types.
- `nTypesCount=30` in the settings file is read as 36 types. For this reason, an **Add** or **Duplicate** that would make 30 types does nothing and shows the message "There cannot be 30 types, because nTypesCount=30 in the settings file is read as 36 types."

### Initialize

- "Default" goes back to the built-in settings. You are asked whether you are sure.
- Any other type becomes a copy of "Default" with the name "Set N" and no extensions. It also gets a new identifier. You are asked to confirm only when the type has extensions.
- At the end, you see the message "... has been initialized."

### Documents after a type was deleted

The type of a document is remembered by its identifier, not by its number. When you add, delete or reorder types, a type chosen with **Temp Apply** does not change. When the chosen type is gone, the type is chosen again from the file name. For the other documents too, the type is chosen again from the file name. Temporary changes of the zoom and the wrapping are undone in documents whose type changed, and stay in documents whose type did not change.

### Import and export

- **Export**: asks for a file name (the first suggestion is the name of the type with `.ini`). It writes the settings of the type, and it writes the definition files of the keyword sets that the type uses to the same place.
- **Import**: when you choose a file, it is checked whether it is the file of a type. When the file was written by a version with a different structure of the settings, you are asked whether to go on. After that, a dialog asks for the following.
  - Where to import to: **Add New**, or the selected type (which is replaced)
  - Where the colors come from: the colors of the file, the colors of one of the types in the list, or a color file (`*.col`) in the folder of the file
- You are not asked when there is already a type with the same name. There can be two types with the same name.

## Temp Apply

Applies the selected type to the current document. Use it when you want a type of your choice instead of the one that is chosen from the name of the document.

- The applied type is fixed until a file is read the next time. The document does not go back to its former type when you save it under another file name.
- Temporary changes of the zoom and the wrapping are undone.
- An empty new document that has not been saved yet changes to the encoding and the line ending that the type has for new documents (see the [Window page](type-page-window.md)).

In a macro, `ChangeType(n)` does the same. `n` is the number in the list of the types plus 1. `ChangeType(1)` is "Default". 0 fixes the current type as it is. Nothing happens with a number larger than the number of types. MATSU Editor also takes the name of a type as a string (`ChangeType("C/C++")`). When several types have the same name, the first one is used.

## File associations (Windows)

There are two check boxes below the list. They associate the extensions of the selected type (except those with `*` or `?`) with MATSU Editor. They are gray for a type without extensions.

With the keyboard, move to a check box with `Tab` and press it with `Space`.

- **Add to Context Menu**: adds "MATSU Editor" to the right-click menu of Explorer. When you turn it off, what MATSU Editor wrote is deleted.
- **Open on Double Click**: a double click opens MATSU Editor. When you turn it off, the default program of the extension goes back to the one from before MATSU Editor (the item in the right-click menu stays). You can press it only while **Add to Context Menu** is on. When you turn **Add to Context Menu** on, this one is turned on too.

The state of the check boxes is read from the registry when you select a type. For a type with several extensions, a box is checked only when it is so for all the extensions. At the first change, you are asked to confirm, because other apps may be affected too.

- Only `HKEY_CURRENT_USER\Software\Classes` of the current user is written. No administrator rights are needed. The default value of the extension `.ext` becomes `MatsuEditor_ext`, and the former value is kept in `MatsuEditorBackup`. The item for the double click is `MatsuEditor_ext\shell\MatsuEditor`. The item of the right-click menu is also written to `SystemFileAssociations\.ext\shell\MatsuEditor`, so that it is shown even when the default app is another program. For the icon of the files, the icon of MATSU Editor is written to `MatsuEditor_ext\DefaultIcon`. After a change, Explorer is notified (`SHChangeNotify`).
- The extensions of a type are treated as extensions, as Windows does (`*.<extension>`). Whole file names (such as `Makefile` and `.bashrc`, which starts with `.`) are not associated. The list of the file type settings itself still chooses the type for such files when they are opened. Words with `*` or `?`, and words with a character that Windows does not allow in file names (`\`, `/`, `:`, `"`, `<`, `>`, `|` and control characters), are left out.
- When you turn a box off, only what MATSU Editor wrote is deleted. The keys of other programs are not touched. The former default value of `.ext` is put back only when `.ext` still belongs to MATSU Editor.
- Windows gives priority to what the user chose in "Default apps". A program cannot change this. When another app opens although the box for the double click is checked, the extension is shown below the list. Choose MATSU Editor for each extension under "Apps", "Default apps" in the settings of Windows.

## File associations (Linux)

The same two check boxes as on Windows are below the list. On Linux, the kind of file (the MIME type, as defined by shared-mime-info) decides, not the extension.

- **Add to Context Menu**: it is gray and cannot be pressed. It shows whether it is declared that MATSU Editor can handle the kinds of the extensions of the type (by the `.desktop` of the package, or by what the check box below wrote).
- **Open on Double Click**: when you press it, MATSU Editor becomes the default app of the kinds of the extensions of the type. When you turn it off, only what MATSU Editor wrote is deleted, and the former default app comes back.

The state of the check boxes depends only on whether MATSU Editor's own `$XDG_CONFIG_HOME/mimeapps.list` makes MATSU Editor the default (and on whether the `.desktop` is installed and the kinds of MATSU Editor are active). The settings of each desktop (`<name of the desktop>-mimeapps.list`) and the settings of the system are not read. For this reason, another app may open although the box is checked, because those settings come first. After you press the box, the desktop itself is asked for its answer with `xdg-mime query default`, for each kind that was written. When the answer is not MATSU Editor, you see the answer with the message "The setting was written, but another setting of the desktop comes first, and MATSU Editor is not the default" (MATSU Editor does not change those files). When there is no `xdg-mime`, nothing is shown.

When you press a box, you are first asked to confirm. After you confirm, the state is read again, and nothing is written when it is already as you want it (when another program changed it while the question was open, the state still becomes the one you pressed for). The writing runs in the background (`update-mime-database` is stopped after 30 seconds). When two MATSU Editors change the same file, they wait for each other with a lock. The setting is for each kind, so it also affects other extensions of the same kind (for example, `text/plain` covers `.conf` and others besides `.txt`, and `tex` of TeX and `cls` of Visual Basic are the same `text/x-tex`).

- What is written is `[Default Applications]` in your own `$XDG_CONFIG_HOME/mimeapps.list` (or `~/.config/mimeapps.list` when that is not set). The ID of `MATSU` (`io.github.stofu5678.matsu-editor.desktop`) is added at the beginning of the entry of the kind. The other lines, the comments, the order and the other apps of the same entry stay as they are. A kind that the `.desktop` does not list in `MimeType=` is also added to `[Added Associations]`. When `[Removed Associations]` has MATSU Editor, it is taken out. Symbolic links are followed, and the permissions of the file are kept.
- For an extension that has no kind in shared-mime-info (such as `rc` and `hm`), pressing the box writes a kind of MATSU Editor to your own `$XDG_DATA_HOME/mime/packages/io.github.stofu5678.matsu-editor-user.xml` and runs `update-mime-database` (the packages do not install such kinds). An extension that you added to a type (such as `xml` and `csv`) is first looked up in the installed MIME databases (`$XDG_DATA_HOME/mime/globs2` and `$XDG_DATA_DIRS/*/mime/globs2`). When there is exactly one kind of text, it is used. When the kind is not text, or there are two or more kinds, the extension is left out. A kind of MATSU Editor is made only for an extension that nobody has a kind for. When there is no `update-mime-database`, a note below the list says that the kinds were written but are not active yet, and the box is not checked. Install `update-mime-database` and press the box again to make the kinds active.
- When you turn a box off, only what MATSU Editor wrote is deleted. The ID of MATSU Editor is taken out of the entries (a line where you wrote other apps stays with those apps), and the kinds of MATSU Editor are taken out of your own XML.
- The state is read when the list opens and each time you select a type. For a type with several extensions, a box is checked only when it is so for all the extensions.
- When the `.desktop` is not found (when you only unpacked the tar.gz), pressing the box gives an error that tells you how to install it. Install the `.desktop` with the steps for the tar.gz in [Installing and Starting](../intro/install.md).
- The following are left out: extensions that shared-mime-info gives to two kinds with the same weight (`ts`, `vb`, `pm`), kinds of documents that are for other apps (`ps`, `rtf`), and kinds that are not text (`pls`, `toc`, `kwd`, `mts`, `tsx`, `sqlite3`). This keeps MATSU Editor from taking over the files of videos and documents. When the type has no other extension, the check boxes are gray.
- A word with a `.` inside, such as `tar.gz`, is an extension with several parts (`*.tar.gz`). Words that start with `.`, and words that cannot have the form `*.<word>`, are left out: those with anything other than half-width letters and digits, `_`, `+`, `-` and `.` (such as Japanese), with more than 40 characters, with an empty part (`a..b`), or with a `.` at the end. An extension with several parts that falls under the pattern of an existing kind (such as `*.gz`) is left out too.
- Where `$XDG_CURRENT_DESKTOP-mimeapps.list` of a desktop such as GNOME or KDE, or the settings in `/etc`, come first, another app may open even when you make MATSU Editor the default here. MATSU Editor reads and writes only your own `mimeapps.list`.

## File associations (macOS)

On macOS, **Open on Double Click** asks macOS to make MATSU Editor the default app, for each kind (UTI) you pressed it for (`setDefaultApplication` of `NSWorkspace`, macOS 12 or later). **Add to Context Menu** cannot be pressed. The app declares the kinds it can open in its `Info.plist` (it is listed under "Open with" in Finder), so the box only shows that state. The declaration does not make anything the default.

- **Declaration**: the `Info.plist` of `MATSU Editor.app` lists in `LSItemContentTypes` the kinds that macOS has for the extensions of the default list of types (`txt` is `public.plain-text`, `c` is `public.c-source` and so on; `LSHandlerRank` is `Alternate`). Kinds of MATSU Editor (`io.github.stofu5678.matsu-editor.ext.<extension>`, a kind of plain text) are declared in `UTImportedTypeDeclarations`, but only for extensions that macOS has no kind for (such as `rc` and `hm`). The declaration is inside the app, and nothing is written when you press a box.
- **When you press it**: you are first asked to confirm. Then macOS is asked for the kind of each extension (`UTType(filenameExtension:)`), and one request is made for each kind (extensions of the same kind are one request together). The requests run in the background, and when all the answers are there, one message tells you the result. The message lists the kinds that MATSU Editor is now the default app for, and the kinds that were refused or failed (in the words of macOS). It also says that macOS may ask you to confirm. When macOS asks, allow it. Kinds that you do not allow do not change. MATSU Editor waits for at most 120 seconds. When you close the list while it waits, it stops waiting (the requests may still go on in macOS).
- **State**: the state of the check boxes depends only on the answers of macOS itself. **Add to Context Menu** is for the kinds that macOS says MATSU Editor can open, and **Open on Double Click** for the kinds where macOS says that MATSU Editor is the app that opens them (`urlForApplication(toOpen:)`). For a type with several extensions, a box is checked only when it is so for all of them. For kinds that another app opens, its name is shown below the list. After a request, macOS is asked again, and when MATSU Editor is not the default, you are told the answer.
- **It cannot be turned off**: macOS has no way to take a default app away. When you press a checked box, a message says that it cannot be turned off and what to do instead. To open the files with another app, select a file with the extension in Finder, choose the app under "Open with" in "Get Info", and press "Change All…".
- The setting is for all files of the same kind. `public.plain-text` also covers plain text other than `.txt`. The question that asks you to confirm says so.
- `ts`, `vb`, `pm`, `ps`, `rtf`, `pls`, `toc`, `kwd`, `mts`, `tsx` and `sqlite3` are left out (for the same reason as on Linux: not to take over the files of videos and documents). Extensions with characters that cannot be used in the declaration (such as `_`, `+` and `.`) are left out too when macOS has no kind for them. Extensions that you added and that macOS has no kind for (they are not declared, so they get a dynamic kind), and kinds that are not text, are named in the list "MATSU Editor could not become the default app of these types". When the type has no other extension, the check boxes are gray.
- When MATSU Editor was not started from `MATSU Editor.app` (but with `cargo run`, for example), macOS does not know MATSU Editor, so the check boxes are gray and cannot be pressed. A note below the list tells you to start it from the `.app`.

## Access keys

A letter such as `(S)` after the name of a button is its access key, used together with `Alt`. Hold `Alt` and press the letter to press the button. The letters of gray buttons do nothing. The letters are the same as in the list of the types in SAKURA Editor.

## Differences from SAKURA Editor

- The two check boxes of the file associations are there on Windows, Linux and macOS. On Linux and macOS they work for each kind of file, as described above, and **Add to Context Menu** cannot be pressed. On macOS, **Open on Double Click** cannot be turned off.
- The dialog is drawn over the text (it is not modal).
- The settings file is `matsu.ini`. When the order of the types changes, all the `[Types(N)]` from the changed number on are written again. SAKURA Editor writes them together when it ends instead.

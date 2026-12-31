<!-- ja: f54cce665353880d -->
# File Location and Shell, Saving, Profiles

These are the **File related** functions that are not in the menus, in one table.

| Function name | Shown name | Key | Macro |
|---|---|---|---|
| `F_FILESAVE_QUIET` | (no name) | None | None |
| `F_OPEN_FOLDER_IN_EXPLORER` | Open Containing Folder | None | None |
| `F_OPEN_COMMAND_PROMPT` | Open Command Prompt | None | None |
| `F_OPEN_COMMAND_PROMPT_AS_ADMIN` | Open Command Prompt As Admin | None | None |
| `F_OPEN_POWERSHELL` | Open PowerShell | None | None |
| `F_OPEN_POWERSHELL_AS_ADMIN` | Open PowerShell As Admin | None | None |
| `F_PROFILEMGR` | Profile Manager | None | None |

None of them has a default key or a macro name. To use them, assign them to a key, the custom menu or the toolbar. All of them except `F_FILESAVE_QUIET` are in the group **File related** of the **Command List** ([Command List](command-list.md)). `F_FILESAVE_QUIET` is not in that list.

`F_FILESAVEAS` (macro `FileSaveAs`) and `F_FILEOPEN_DROPDOWN`, which are in the same group, are explained on the pages about saving and opening in the chapter "Commands: File".

## Saving (quietly)

`F_FILESAVE_QUIET`: saves with the same steps as **Save**. However, in a document without a file, it does not ask for a name and does nothing.

- In a document with a file, it is the same as **Save**.
- In a document without a file, it shows no save dialog and saves nothing.

## Open Containing Folder

`F_OPEN_FOLDER_IN_EXPLORER`: shows the file of this document in the file manager of the OS.

| OS | Behavior |
|---|---|
| Windows | Explorer opens with the file selected |
| macOS | Finder opens with the file selected |
| Linux | Opens the file manager of the desktop. If that is not possible, opens the folder with `xdg-open` |

## Opening a shell

The shell opens in the folder that contains the file of this document.

| Function | Windows | macOS | Linux |
|---|---|---|---|
| Open Command Prompt | Opens `cmd.exe` of the environment variable `COMSPEC` in the folder | Opens Terminal in the folder | Opens the first terminal found on the system in the folder (in the order `x-terminal-emulator`, the terminals of the major desktops, `xterm`) |
| Open Command Prompt As Admin | Opens it in the same way with administrator rights | Not available (the status bar says so) | Not available (same) |
| Open PowerShell | Opens `powershell.exe` in the folder (it stays open with `-NoExit`) | If `pwsh` is installed, opens it in the folder, inside Terminal. If not, not available | If `pwsh` is installed, opens it in the folder, inside the terminal above. If not, not available |
| Open PowerShell As Admin | Opens it in the same way with administrator rights | Not available | Not available |

- For a file in a network folder (in the form `\\server\share`), the command prompt of Windows cannot be opened.
- PowerShell moves to the folder of exactly that name even when the name has `[` or `*` (`-LiteralPath` is used).

## When there is no file

In a document without a file (still new), **Open Containing Folder** and the 4 functions that open a shell open nothing. The status bar shows "Not available: the document has no file". A macro does not stop with an error and goes on. SAKURA Editor beeps in this case.

When something could not be opened, the status bar shows the reason why it is not available, or "Could not open it: ...".

## Profile Manager

`F_PROFILEMGR` opens a screen where you choose a profile (a set of settings with a name). The same screen opens when you start with `-PROFMGR`. The screen is made like the Profile Manager of SAKURA Editor and is a separate window.

| Part | Behavior |
|---|---|
| List | "(default)" at the top is the profile without a name (the place of the settings file itself). The row of the default that is used at startup has `*` after the name. Choose with the up and down keys, Home, End and a click |
| Start(S) | Starts a new MATSU Editor with the chosen profile. (Before that, it checks that the profile is still in the list. If another Profile Manager renamed or deleted it, "The chosen profile is not in the list." appears, the list is read again, and the screen stays open.) A profile belongs to a process, so a new process starts (the same as starting with `-PROF=name`). The screen closes |
| Close(X) | Closes without doing anything (the same as Esc and the close button of the window). If the screen opened at startup, the startup is canceled |
| New(N) | You enter a name, and it is added at the end of the list. It cannot be created if there is a "file" of the same name |
| Rename(R) | Changes the chosen name. If the profile has a folder, the folder is also moved to the new name, next to where it is now (the place does not change; you can also change only upper and lower case). A profile in use cannot be renamed. If the folder cannot be moved, "Failed to change the name." appears with the reason of the OS. Not available for "(default)" |
| Delete(D) | Removes the chosen name from the list. The folder of the profile and the settings in it are not deleted and stay as they are. A profile in use cannot be deleted. Not available for "(default)" |
| Set Default(F), Clear Default(C) | Makes the chosen row the default that is used at startup. Clearing goes back to the state where no default is set |
| Set as default and start(E) | When you press Start(S), makes the chosen row the default |
| Help(H), F1 | Opens this page |

A name cannot have the characters `/` `\` `*` `?` `<` `>` `&` `|` `:` `"` `'` and tab, or `..`. A name in the list (including "(default)"), or one that differs from it only in upper and lower case, cannot be used either. A name has up to 259 characters.

The list is written to `matsu_prof.ini` at every change. To write it, `matsu_prof.ini.lock` is locked (so that other windows and the screen at startup do not write at the same time; if the lock cannot be taken after a few seconds, a message box tells you), the file is read again, and only that one change is added. Changes that other windows or the screen at startup made are never overwritten with an old list. If the file could not be written, a message box tells you and nothing changes. Renaming writes the list first and then moves the folder. If the folder cannot be moved, only the name of that row in the current list is put back.

The check box **Set as default and start** is written only when you change it on this screen (if you do not change it, the value in the file stays).

"In use" means that a MATSU Editor running with a named profile has locked `in-use-<process number>.lock` (one for each process) in the folder of that profile. When several MATSU Editors run with the same profile, it is in use as long as any one of them is running. At startup, before it reads the settings of the profile, MATSU Editor locks `matsu_prof.ini.lock`, and inside that lock it decides the place of the folder of the profile and sets the mark (the settings are read from the place that was decided). Renaming also checks the mark and moves the folder inside the same lock, so either the startup or the renaming is finished first. If the lock cannot be taken, the mark is set without the lock, and this is written to the log. The lock belongs to the process, so the OS releases it when MATSU Editor ends, even after a crash (a file that is left holds nothing, and a process with the same number uses it again). On macOS and Linux, the lock works only for programs that use locks (MATSU Editor).

The folder of a profile is the place where a MATSU Editor started with `-PROF=name` looks for `matsu.ini`. On Windows with `matsu.ini` next to the program file, it is the place next to the program file if `name\matsu.ini` is there. If not, it is `%APPDATA%\matsu-editor\name`. The screen opens at startup in these cases.

- When you give `-PROFMGR`.
- When there is no `-PROF=`, `matsu_prof.ini` exists, and its default is not set (`nDefaultIndex` is -1 or greater than the number of names).

When `matsu_prof.ini` does not exist, or when the default is set, the screen does not appear, and MATSU Editor starts with the default profile (or with the profile without a name if there is none).

The place and the format of `matsu_prof.ini` are on the page [The Settings File matsu.ini](../intro/settings-file.md). The difference from SAKURA Editor is that MATSU Editor starts without the screen also when "(default)" is the default (SAKURA Editor shows the screen every time).

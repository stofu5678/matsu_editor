<!-- ja: a52c375f50ce2583 -->
# The Settings File matsu.ini

The settings of MATSU Editor are saved in a text file named `matsu.ini`. Its format is the same as that of the `sakura.ini` of SAKURA Editor. The name and the location are different so that the two are not mixed up. MATSU Editor neither reads nor writes `sakura.ini`.

## Location {#location}

MATSU Editor looks in the following places from top to bottom and uses the first file it finds. If there is none, it creates the file at the start in the last place of the table (and writes the [display language](#language) in it).

| OS | Places searched (from the top) |
|---|---|
| Windows | 1. `matsu.ini` in the same folder as the program (portable use)<br>2. `%APPDATA%\matsu-editor\matsu.ini` |
| macOS | `~/Library/Application Support/matsu-editor/matsu.ini` |
| Linux | `$XDG_CONFIG_HOME/matsu-editor/matsu.ini`. If `XDG_CONFIG_HOME` is empty or not an absolute path, `~/.config/matsu-editor/matsu.ini` |

On Windows, a `matsu.ini` next to the program is used, so you can carry the program and its settings around together. The installer does not create a `matsu.ini` in the installation folder, because that would fix MATSU Editor to portable use.

### The settings file next to the program (choosing the location)

SAKURA Editor has a file named `sakura.exe.ini`. If you put the corresponding file next to the program of MATSU Editor, you can choose the location of `matsu.ini`. Its name depends on the OS.

| OS | Name and place of the file |
|---|---|
| Windows | `matsu.exe.ini` in the same folder as `matsu.exe` |
| macOS | `matsu.app.ini` in the folder that contains `MATSU Editor.app` (not inside the `.app`: a file there breaks the signature) |
| Linux | `matsu.bin.ini` in the same folder as the program `matsu` (`matsu.ini` would clash with the settings file) |

Without this file, the table above holds. With it, the following values of `[Settings]` decide. A file that cannot be read is treated as if it did not exist.

```ini
[Settings]
MultiUser=1
UserRootFolder=0
UserSubFolder=matsu-editor
```

- `MultiUser`: with 0 (default), `matsu.ini` is next to the program (on macOS, in the folder that contains the program). This is for portable use. With any other value, it is in a place for each user: `<root>/<UserSubFolder>/matsu.ini`
- `UserRootFolder`: the root. 0 (default; values out of range also count as 0) is `%APPDATA%` on Windows, and on macOS and Linux the settings folder of the table above (`~/Library/Application Support`, or `$XDG_CONFIG_HOME` or `~/.config`). 1 is your user folder, 2 is your Documents (a folder named `Documents` is looked for in your user folder), and 3 is `Desktop` in your user folder
- `UserSubFolder`: the name of the folder below the root. If it is missing or empty, it is `matsu-editor`

If `MultiUser=1`, the `matsu.ini` for the user does not exist yet, and there is a `matsu.ini` next to the program, the first start copies that file once to the place for the user. (SAKURA Editor reads the file next to the program and saves to the one for the user, so the settings carry over. The result is the same.) The original file remains, and an existing file for the user is never overwritten. The copy is made with a hard link, so that another start never reads a half-written file and a file created in the meantime is not overwritten. If the file system has no hard links (exFAT, for example) or the copy fails for another reason, nothing is copied and neither file is changed. MATSU Editor then starts with the initial settings, and the status bar tells you that the settings next to the program could not be carried over, together with both locations. Copy the file by hand if you need it. After that, settings are written as usual (the copy is not tried again and again: once there is a `matsu.ini` for the user, nothing is copied). Only `matsu.ini` is copied (with a profile, the `matsu.ini` in its subfolder).

This file is read only once, when MATSU Editor starts. After you change it, exit MATSU Editor and start it again. The names of keys and sections are not case-sensitive, and spaces around them, as in `MultiUser = 1`, are allowed (the same rules as `GetPrivateProfileString` of Windows).

### bIniReadOnly (do not write the settings file)

If `[Other]` in `matsu.ini` has `bIniReadOnly=1`, MATSU Editor does not write `matsu.ini` while it runs. What you change in the settings dialogs, the histories (recently used files, searches, external commands), the print settings and the window positions are all gone when it ends. Until then, your changes work (other windows see them too). The next start goes back to what `matsu.ini` says.

```ini
[Other]
bIniReadOnly=1
```

- This is decided once, when `matsu.ini` is read at the start. Changing the file later has no effect until the next start. If the file does not exist, cannot be read or does not have the key, MATSU Editor writes the settings
- The value is read in the same way as in SAKURA Editor. If the number at the beginning of the value is not 0, it is on (`1`, `2`, `-1`, `1abc`). `0`, an empty value and text that does not start with a number (such as `true`) are off
- Not only is `matsu.ini` not written: no temporary files or lock files are made in the settings folder either
- Other files in the folder of the same `matsu.ini` (`plugins.ini`, `plugins\`, `databases.ini` and `unsaved\` in the table under "Files in the same folder" below, and the list of profiles `matsu_prof.ini`) are not covered by this key. In SAKURA Editor too, the things that correspond to them are outside `sakura.ini` or do not exist. You can also still export key assignments, menus and so on to a file of your choice
- The copies made at the start (from the `matsu.ini` next to the program to the place for the user, and from the settings of the former name) happen before `matsu.ini` is read and only create a file that does not exist yet, so this key does not stop them. An existing `matsu.ini` is not changed

### Profiles

If you start MATSU Editor with `-PROF=name`, it makes a subfolder "name" in the folder above and uses the `matsu.ini` in it.

```text
matsu -PROF=work
```

When there is a settings file next to the program, a profile is a subfolder in the same way (with `MultiUser=1`, `<root>/<UserSubFolder>/name/matsu.ini`).

On Windows without the settings file next to the program, the order of the search is the same with a profile. `work\matsu.ini` in the folder of the program is looked for first and used if it exists. Otherwise `%APPDATA%\matsu-editor\work\matsu.ini` is used. When you use a portable profile, take care not to edit the file in `%APPDATA%` by mistake. Settings are also saved to the file that was found.

On macOS and Linux, it is `work/matsu.ini` in the folder of the table above. Different profiles have different settings and run as different processes.

You choose a profile in the Profile Manager. Open it by starting with `-PROFMGR`, or with the function `F_PROFILEMGR` of the **File** group (assign it to a key or a custom menu). [File Location and Shell, Saving, Profiles](../help-other/file-shell.md) explains how to use it.

The list of profiles is written to `matsu_prof.ini` next to the settings file (the name is `matsu.ini` without its extension, plus `_prof.ini`). A process started with `-PROF=` also uses the `matsu_prof.ini` one folder up (not the one in the subfolder of the profile), so the list is the same for all profiles. The format is the same as that of the `sakura_prof.ini` of SAKURA Editor: `[Profile]` has `nCount`, `P[1]` and so on, `nDefaultIndex`, `szDllLanguage` and `bDefaultSelect`.

## Files in the same folder

MATSU Editor puts other files and folders next to `matsu.ini`.

| Name | Description |
|---|---|
| `unsaved\` | Copies of unsaved documents, used to bring them back at the next start |
| `plugins.ini` | Record of the plugins that you allowed to be enabled |
| `plugins\` | The folders of the plugins and the values of their options |
| `databases.ini` | Settings of the database connections (passwords are not written) |

MATSU Editor works without them. They are created when they are needed.

## Format of the file

- The encoding of a newly created file is UTF-8 (with a BOM). A file without a BOM is read as Shift_JIS. An existing file is written back in its current encoding. It changes to UTF-8 (with a BOM) only when a character has to be written that Shift_JIS cannot express
- `key=value` lines stand below a `[section name]`
- Lines that start with `;` or `//` are comments
- If the same key appears twice, the first one is used
- The line ending of a newly created file follows the OS (CRLF on Windows, LF on macOS and Linux). An existing file is written back with its current line ending

When MATSU Editor writes the file back, it does not delete lines that it read but did not use (comments, unknown sections and keys). This keeps the settings of functions that do not exist yet.

## Items only in MATSU Editor

Items that SAKURA Editor does not have are in the section `[MATSU]`, which SAKURA Editor does not use, or in keys that it does not use. Opening `matsu.ini` with SAKURA Editor does no harm.

| Section | Key | Description |
|---|---|---|
| `[MATSU]` | `nMacKeyLayout` | How key assignments are read on macOS. `0` is the standard, `1` is Control for everything, `2` treats Cmd as Ctrl |
| `[MATSU]` | `KeepUnsaved`, `KeepUnsavedNoAsk`, `KeepUnsavedMaxMB` | Copies of unsaved documents: whether to keep them, whether to exit without asking, and the limit for one document (in MB; `0` is no limit, the default is 64) |
| `[MATSU]` | `Language` | Display language. `ja` is Japanese, `en` English, `zh-Hans` Simplified Chinese, `fr` French, `es-ES` Spanish, `ko` Korean, `pt-BR` Brazilian Portuguese and `de` German. See "Display language" below |
| `[MainMenu]` | `nMatsuMainMenuVer` | Version used to add the items only in MATSU Editor to the main menu |
| `[CustMenu]` | `nMatsuCustomMenuVer` | Version used to add the items only in MATSU Editor to the right-click menu |
| `[Terminal]` | `Shell`, `ScrollbackLines`, `OptionAsMeta` | Settings of the shell tabs |

The toolbar buttons work the same way. The buttons only in MATSU Editor use numbers after the last one in the table of SAKURA Editor (481). At present, 482 is **Copy Using LF** and 483 is **Copy Using CR**. SAKURA Editor shows a button whose number is not in its table as a gray button without a picture or a function, and nothing breaks.

You can change most of these in the settings dialogs. Before you edit them by hand, exit MATSU Editor.

### Display language {#language}

The language of the menus and messages is decided at the start, in this order.

1. `Language` in `[MATSU]` of `matsu.ini`
2. If it is not there, `szLanguageDll` in `[Common]`, the key of SAKURA Editor. `sakura_lang_en_US.dll` means English and `sakura_lang_zh_CN.dll` Simplified Chinese. This key is only read, never written
3. If neither is there but `matsu.ini` exists, Japanese
4. If there is no `matsu.ini` (the first start), the language of the OS: Japanese, Simplified Chinese, French, Spanish, Korean or German if the OS uses that language, Brazilian Portuguese if the OS is in Portuguese, and English for a language that MATSU Editor does not have (including Traditional Chinese)

The language decided at the first start is written to `matsu.ini` as `Language` at once. If you change the language of the OS later, the language of MATSU Editor stays the same. To change it, use the [**Window**](../common-settings/page-window.md) page of the common settings. Before you edit `Language` in the file by hand, exit MATSU Editor. If you edit it by hand, default values that are already saved (the format of the title, the names of the file types and so on) stay in the former language. The name of an unknown language is treated as if it were not there (it is not overwritten).

The Profile Manager that appears at the start comes before a profile is chosen, so it first looks at `szDllLanguage` in `matsu_prof.ini` (`ja`, `en`, `zh-Hans`, `fr`, `es-ES`, `ko`, `pt-BR`, `de`, or the name of a DLL of SAKURA Editor). If that is not there, it looks at the `matsu.ini` of the default profile (or, without a default, of the profile without a name) in the order above.

## Settings of the former name

If there is a settings file from the time when the product had another name, it is carried over at the start. When there is no `matsu.ini` in the new place and the settings file of the former name is in the former place, the contents of that folder are copied to the new place. The old files are not deleted or changed. The status bar tells you when this has happened. This mechanism is planned to be removed in version 1.0.

## Using the settings of SAKURA Editor

There is no function yet that imports the `sakura.ini` of SAKURA Editor directly. Copy it in the following way.

1. Copy `sakura.ini` to the folder described in "Location" above
2. Rename it to `matsu.ini`

The format is the same, so MATSU Editor can read the contents of `sakura.ini`. Some items are not used, or belong to functions that do not exist yet. MATSU Editor keeps the items that it does not use when it writes the file back. Values that are specific to Windows (fonts, window positions, paths) have to be adapted on another OS. This procedure rests on the decision that MATSU Editor reads and writes the same format as `sakura.ini` (`docs/adr/0010-sakura-compatible-settings.md`). It had not been tested with a real settings file of SAKURA Editor when this page was written.

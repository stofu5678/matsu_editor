<!-- ja: 41d99adac9ec17de -->
# Differences from SAKURA Editor

MATSU Editor aims to feel like SAKURA Editor. Even so, there are some differences. The list of functions and of what is still missing is kept in `docs/sakura-gaps.md` (the list of differences, in Japanese). This page is a summary of it.

## Names and settings

| Item | SAKURA Editor | MATSU Editor |
|---|---|---|
| Settings file | `sakura.ini` | `matsu.ini`. The format is the same, but the location is different ([The Settings File matsu.ini](settings-file.md)) |
| Location of the settings | Normally next to the program. `sakura.exe.ini` can change it to a place for each user | By default, a fixed place for each OS. With `matsu.exe.ini` (Windows), `matsu.app.ini` (macOS) or `matsu.bin.ini` (Linux) next to the program, you can choose between next to the program and a place for each user, as in SAKURA Editor ([The Settings File matsu.ini](settings-file.md)) |
| `bIniReadOnly` | When `bIniReadOnly` in `[Other]` is 1, the settings file is not written | Read in the same way ([The Settings File matsu.ini](settings-file.md)). When it is 1, `matsu.ini` is not written |
| Line ending of a new document | Depends on the settings | By default, it follows the OS (CRLF on Windows, LF on macOS and Linux). If the file type settings have one, that one is used |

MATSU Editor neither reads nor writes the settings files of SAKURA Editor. You can use both at the same time without mixing their settings.

## Differences in behavior

- **One process**: SAKURA Editor runs one process for each window and a control process that stays resident. MATSU Editor is one process for each settings file in use. A second or later start hands its arguments to the running process and ends
- **Dialogs**: most of MATSU Editor's own dialogs are not modal. They open as separate windows, and you can go on editing behind them while they are open. The reason is that GPUI, the library that draws the screen, has no modal child windows. However, **About MATSU Editor** and the dialog for entering one line of text appear on top of the text inside the window. Until you close them, keys do not reach the text behind them
- **File dialogs**: the dialogs for opening and saving are those of the OS. The old-style dialogs of Windows are not available
- **Printing**: choosing the printer is left to the print dialog of the OS
- **Window functions**: on Linux, arranging windows and **Always on Top** are not available, because the OS does not allow them

## Features that are not there yet

The following features are missing in the current MATSU Editor or work only in part.

| Feature | State |
|---|---|
| Staying resident in the task tray, shortcut key of the tray | The settings are gray. `-NOWIN` is only read and does nothing |
| Display languages other than Japanese, English, Simplified Chinese, French, Spanish, Korean, Brazilian Portuguese and German | Not available yet. You can choose one of these 8 on the **Window** page of the common settings |
| Dark mode | The setting is gray |
| Gray items in the common settings | They have no effect (they are shown in gray) |
| Best-fit tables | Not used. Characters that cannot be converted become `?` |
| `-GROUP=` and `-DEBUGMODE` on the command line | Accepted and ignored, except that `-DEBUGMODE` sets the file type to `output` |
| Help buttons of dialogs | Some dialogs do not have one |

Some other functions of SAKURA Editor are missing too. See the list of differences for the details.

## Things that are built differently

### Regexes

SAKURA Editor uses `bregonig.dll` (which contains Onigmo). MATSU Editor has Onigmo built in. It is made to match the regexes of SAKURA Editor, but details can differ. The details of matching across several lines are still being compared with SAKURA Editor.

### Macros

- Key macros (`.mac`) are run by the program itself
- VBScript and JScript, which SAKURA Editor runs through WSH, do not run as they are. MATSU Editor comes with interpreters for Lua, JavaScript (QuickJS), Ruby (mruby) and Python (MicroPython). You can also use Node.js, Python, Ruby, PHP and others that you have installed
- The parts of JScript macros that do not use `WScript` or `ActiveXObject` are expected to run as JavaScript
- Macros in VBScript have to be rewritten in another language

### Plugins

The definition file of a plugin (`plugin.def`) is read in the same form as in SAKURA Editor. The differences are as follows.

- Pressing **Install Plugin** does not enable the plugin at once. A confirmation appears when you add it, and it runs only after you set it to **Enabled** in the list
- Plugins run in a separate process. SAKURA Editor calls a smart indent plugin synchronously for every character. MATSU Editor calls it only for line breaks and for the characters that the plugin declares, after the command

### Migemo

You can use Migemo (searching Japanese text by typing Latin letters) in Incremental Search. You install the library and the dictionary yourself (they are not included). Only `utf-8` dictionaries work.

### File associations

In the File Type List you can change the file associations of Windows, Linux and macOS. On Linux, they are written for each kind of file (MIME type) to your own `mimeapps.list`. On macOS, the app declares the types, and macOS is asked to change the default app for each type (UTI). They cannot be removed there, because macOS has no operation for it.

## Bugs of SAKURA Editor that are fixed

Obvious bugs of SAKURA Editor are corrected in MATSU Editor. For example:

- SAKURA Editor ignores a request to save in UTF-16
- SAKURA Editor 2.4.2 ignores a request to save in code page 51932 (Windows answers that 51932 is not a usable code page, so the encoding of the saved document stays as it was). MATSU Editor saves in 51932 (EUC of MS-CP51932). For 20932 (EUC of JIS X 0208 and JIS X 0212), it saves the same bytes as SAKURA Editor

## Features only in MATSU Editor

Some features do not exist in SAKURA Editor: shell tabs, previews, handling of huge files, automatic saving of unsaved documents, databases, encoding and decoding, and more. Their pages are in the chapter "Features Only in MATSU Editor".

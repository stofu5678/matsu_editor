<!-- ja: 366a4bbe27bf322b -->
# Writing plugin.def

`plugin.def` is the definition file that you put in the folder of a plugin. It holds the name, the moments when the plugin runs (jacks), the commands and the options. The format is INI. It is read in the same form as the `plugin.def` of SAKURA Editor, so definition files written for SAKURA Editor can be read too.

MATSU Editor never changes `plugin.def`.

## Encoding

- With a BOM at the beginning, the file is read as UTF-8.
- Without a BOM, it is read as Shift_JIS.

If you write anything other than ASCII characters, such as Japanese, save the file as UTF-8 with a BOM. The encoding of the handler scripts is another matter: only UTF-8 can be used ([What a Handler Can Use](plugin-api.md)).

## Overrides for a language

If you put `plugin_ja_JP.def` in the `local` folder of the folder that has `plugin.def`, it can override these items.

- `Name`, `Description` and `Url` in `[Plugin]`
- `.Label` in `[Plug]` and `[Command]`
- `.Label` and `.Select` in `[Option]`
- `S[n]` in `[String]`

Only the items that you write are overridden. The others stay as in `plugin.def`. The file that is read is always `plugin_ja_JP.def`, whatever the display language is. There is no setting that changes this language.

## Example

```
; An example of plugin.def (UTF-8 with a BOM).
[Plugin]
Id=jp.example.hello
Name=Hello
Description=Inserts a greeting.
Type=wsh
Author=Example
Version=1.0.0
Url=https://example.com/

[Plug]
DocumentOpen=opened.js
DocumentOpen.Label=Say hello when a file is opened

[Command]
C[1]=insert.js
C[1].Label=Insert a greeting

[Option]
O[1].Section=Hello
O[1].Key=Greeting
O[1].Label=Greeting
O[1].Type=Str
O[1].Default=Hello

[Wsh]
UseCache=0
```

## `[Plugin]`

| Key | Description |
|---|---|
| `Id` | The ID of the plugin. Required. The rules for its characters are in [Installing a Plugin](plugin-install.md) |
| `Name` | The name shown in the list. Empty if it is missing. The submenu of the commands uses the folder name if it is missing |
| `Description` | The description shown below the list |
| `Type` | `wsh` or `script`. Upper and lower case are not distinguished. Both are treated the same. `script` is a name that MATSU Editor added, so that the name does not suggest the scripts of Windows. `dll` does not run |
| `Author` | The author. Shown on the confirmation screen |
| `Version` | The version. Shown on the confirmation screen |
| `Url` | The distribution site. The **Distribution Site** button opens it |

## `[Plug]`

Ties handlers to jacks.

```
[Plug]
Outline=outline.js
Outline.Label=Markdown headings
Outline[1]=other.js
Outline[1].Label=Another outline
```

- The key is the name of the jack (11 of them, see [What Is a Plugin](plugin-concept.md)). To write several handlers for the same jack, go on with `JackName[1]`, `JackName[2]`. The numbers go up to 49.
- Write the numbers without a gap. After a gap, nothing more is read.
- `JackName.Label` and `JackName[n].Label` are the names shown in lists. If they are missing, the file name of the handler is used. For `Outline`, `SmartIndent` and `Complement` this is the name of the choice in **File Type Settings**.
- A handler is a file in the folder of the plugin. You can write either `/` or `\` as the path separator.

## `[Command]`

Defines commands.

| Key | Description |
|---|---|
| `C[1]` to `C[49]` | The file of the handler. Write them from 1 without a gap. After a gap, nothing more is read |
| `C[n].Label` | The name shown in menus and other places. If it is missing, the file name of the handler |
| `C[n].Icon` | The file name of the icon (BMP). It is a path relative to the folder of the plugin and cannot point outside it. A BMP whose width and height are equal is scaled down to 16×16 and used on the toolbar and in the menu. The color of the top left pixel becomes transparent. If the file is missing, cannot be read, or its width and height differ, the default picture is used |

## `[Option]`

Defines the values that the user can change in the dialog of **Properties** ([Plugin Options](plugin-options.md)).

| Key | Description |
|---|---|
| `O[n].Key` | The key under which the value is written. Required. `n` is 1 to 99 |
| `O[n].Section` | The section in which the value is written. If you leave it out, the section of the option before it is used. If you leave it out in the first option, that option is ignored |
| `O[n].Label` | The name shown in the dialog. If it is missing, `Key` |
| `O[n].Type` | `Str` (string), `Dir` (folder), `Bool` (on and off), `Int` (integer), `Sel` (selection). Upper and lower case are not distinguished. Any other value becomes `Str` |
| `O[n].Default` | The default value |
| `O[n].Select` | The choices of `Sel`, separated by `\|`. With `shown text:value` you can give a value that differs from the shown text. Without `:` both are the same |

An option without `Key` is skipped, and reading goes on with the next number.

## `[String]`

Write the strings that the plugin uses in `S[1]` to `S[99]`. A handler reads them with `Plugin.GetString(n)`. They are useful for the overrides for a language.

## `[Wsh]`

| Key | Description |
|---|---|
| `UseCache` | With `1`, the process is kept after a call and used for the next one. The default is `0`: a process is started and ended for each call |

`SmartIndent`, `Complement` and `ComplementGlobal` are called by key operations, so only a plugin whose process is kept can use them. Set `UseCache=1`, or `Resident=1` in `[Matsu]` (next section).

## `[Matsu]`

Items that MATSU Editor added. SAKURA Editor does not read this section, so the same plugin can run in both SAKURA Editor and MATSU Editor.

| Key | Description |
|---|---|
| `Resident` | With `1`, the process is kept, the same as with `UseCache=1` |
| `SmartIndent.Chars` | The characters for which `SmartIndent` is called besides the line break. Write them one after the other, like `}` ([Smart Indent](plugin-smart-indent.md)) |

## `[DLL]`

`Name` is the item for the file name of a DLL. MATSU Editor does not run DLL plugins, so it is not read.

## Limits

| Item | Limit |
|---|---|
| Plugins that can be registered | 40 |
| Commands of one plugin | 49 |
| Handlers of one jack | 50 (numbers 0 to 49) |
| Options of one plugin | 99 |
| Strings of one plugin | 99 |

## Differences from SAKURA Editor

- `[Matsu]` and `Type=script` were added by MATSU Editor.
- In SAKURA Editor, `UseCache` in `[Wsh]` is a setting to remember the script. In MATSU Editor it is a setting to keep the process. How a handler runs inside a process that is kept is described in [JavaScript (QuickJS)](lang-quickjs.md), [JavaScript (Node.js) and TypeScript](lang-node.md), [Python](lang-python.md), [Ruby](lang-ruby.md), [PHP](lang-php.md), [PowerShell](lang-powershell.md), [Perl](lang-perl.md), [Emacs Lisp](lang-emacs-lisp.md) and [AppleScript](lang-applescript.md).
- `Type=dll` does not run.

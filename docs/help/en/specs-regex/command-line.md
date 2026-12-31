<!-- ja: f9f838df9a8bd18c -->
# Command Line Options

These are the options that you can give when you start MATSU Editor. You write them in the same way as the options of SAKURA Editor (`-X=`, `-GREPMODE` and so on).

```sh
matsu [--separate-process] [options of SAKURA Editor] [--] [file...]
```

## How it starts

- When a MATSU Editor with the same settings file (`matsu.ini`) is already running, the new start passes the files and the options to that process and ends at once. The process that receives them opens the window (ADR-0016).
- With `--separate-process`, it does not look for another process and runs as an independent process (an option for development and testing).
- When you give no file, it opens one empty new document.
- A file with a relative path is relative to the working folder at startup. A URL that starts with `file:///` can also be opened as a file.
- When the settings restore the documents of the last time, a start that asks for nothing but a window (no file, no macro, no Grep and no other option) does not make a new window.

## How options are read

- An argument that starts with `-` is an option (one that is quoted as a whole, such as `"-X=1"`, is read too). Upper and lower case in the names are the same.
- Write the value after `=` or `:` (`-X=10`, `-X:10`).
- Unknown options and options without a value that they need are ignored.
- The quotes around the value of an argument are removed. In the values of `-GKEY=` `-GREPR=` `-GFILE=` `-GFOLDER=` `-M=` and in quoted file names, `""` is read as one `"`.
- All arguments after `--` are file names, even when they start with `-`.
- All arguments that are not options are file names.

## Options for opening files

| Option | Meaning |
|---|---|
| `-X=column` `-Y=line` | The position of the cursor after opening. Counted from 1. The column is counted in UTF-16 units. A value less than 1 is the same as not given |
| `-VX=column` `-VY=line` | The column and the line shown at the top left of the window after opening. Counted from 1. Used only when both are given |
| `-CODE=number` | The encoding to read the file with. The numbers are in the table below. `99` is auto-detection |
| `-R` | Opens in view mode (read only) |
| `-TYPE=extension` | Chooses the document type as for a file with this extension. If it is longer than 7 characters, it is cut at 7 characters |
| `-M=macro` | The macro to run after opening. When there is no `-MTYPE=` or it is `file`, this is the name of a file. Otherwise it is the text of a macro in that language |
| `-MTYPE=kind` | Decides what `-M=` is. An extension (such as `js`) names the language |
| `-PROF=name` | Chooses a profile. Its settings file is in the folder of that name below the place of `matsu.ini`. When the name is empty, it is the default profile |
| `-PROFMGR` | Opens the Profile Manager at startup, even when there is `-PROF=`. **Close** cancels the startup. For when it opens without any option, see [The Settings File matsu.ini](../intro/settings-file.md) |
| `-@=file` | Reads a file with options and file names (a response file). The last one given is used |

- `-X=` `-Y=` `-VX=` `-VY=` `-CODE=` `-R` apply to all files that are opened at startup.
- `-TYPE=` `-M=` `-SX=` `-SY=` `-WX=` `-WY=` apply only to the first document that is opened at startup.
- When you give a file that is already open, it is not read again, and its window comes to the front. With `-Y=`, the cursor moves to that line (and with `-X=`, to that column).
- In a start that opens an empty document, `-TYPE=`, `-CODE=` and `-R` apply to that document. When `-CODE=` is the same as the default encoding of the document type, the settings of the type are used. If it is different, the document has that encoding, the default BOM for it, and CR LF as the line ending.
- Write a response file in UTF-8 (with BOM) or Shift_JIS. Its contents are split at spaces and read as further arguments of the same start. The lines of the file are joined with nothing between them.
- When there is neither `-PROFMGR` nor `-PROF=`, the profile is decided by the default in `matsu_prof.ini` next to the settings file (`CDlgProfileMgr::TrySelectProfile` of SAKURA Editor). When the file does not exist, it starts with the profile without a name. When the default is not set (`nDefaultIndex` is -1 or greater than the number of names), the Profile Manager opens.
- A Grep that writes its result to the standard output (`-GOPT=U`) uses no screen, so it runs with the profile without a name and does not open the Profile Manager (it does when there is `-PROFMGR`).
- The name of `-PROF=` is ignored when it has a folder separator, a drive, `.`, `..`, a control character or any of `/ \ : * ? " < > |`, or when it has 260 characters or more.

### Numbers of the encodings (`-CODE=` `-GCODE=`)

| Number | Encoding |
|---|---|
| 0 | Shift_JIS |
| 1 | JIS (ISO-2022-JP) |
| 2 | EUC-JP |
| 3 | UTF-16LE |
| 4 | UTF-8 |
| 5 | UTF-7 |
| 6 | UTF-16BE |
| 7 | CESU-8 |
| 8 | Latin1 |
| 12000, 12001 | UTF-32LE, UTF-32BE |
| 99 | Auto-detection |

- A number greater than 8 is the number of a Windows code page. Only the code pages that MATSU Editor has can be used. A number that it does not have is the same as auto-detection ([Encodings](encodings.md)).

## Options for the window

| Option | Meaning |
|---|---|
| `-SX=width` `-SY=height` | The size of the new window (in pixels). As in SAKURA Editor, the size is the value minus 1. 0 or less is the default size |
| `-WX=x` `-WY=y` | The position of the top left of the new window. The value is used as it is |

- The size and the position apply only when a new window is made. They do not apply to a new tab.

## Options for Grep

| Option | Meaning |
|---|---|
| `-GREPMODE` | Opens a Grep window and searches at once. When there is no `-TYPE=` before it, the document type is `grepout` |
| `-GREPDLG` | Opens the Grep dialog without starting the search. Works only together with `-GREPMODE` |
| `-GKEY=condition` | The text to find |
| `-GREPR=replacement` | The text to replace it with, for Grep Replace. It may be empty |
| `-GFILE=files` | The patterns of the files to search. Patterns to exclude (`!file`, `#folder`) can be given too |
| `-GFOLDER=folder` | The folder to search. Separate several with `;`. A relative path is relative to the working folder |
| `-GCODE=number` | The encoding to read the files with. When it is not given, Shift_JIS. `99` is auto-detection |
| `-GOPT=letters` | The letters of the table below, one after another (capitals only) |

Write the letters of `-GOPT=` without spaces (`-GOPT=SLR`). Letters without a meaning are skipped.

| Letter | Meaning |
|---|---|
| `S` | Also search subfolders |
| `L` | Case sensitive |
| `R` | Regex |
| `W` | Match whole word |
| `U` | Writes the result to the standard output, not to a window (see below) |
| `K` | Auto-detection of the encoding (an old way to write it) |
| `P` | Sets the result output to **Matched line** |
| `N` | Sets the result output to **Non-matching line** (with neither, it is **Matched part**) |
| `1` `2` `3` | The output format. 1 is **Normal**, 2 is **Each file**, 3 is **Result only** |
| `F` | Only the first match in each file |
| `B` | Output with paths relative to the base folder |
| `D` | Output by folder |
| `C` | Uses the text on the clipboard as the replacement (Grep Replace) |
| `O` | Makes backups (Grep Replace) |
| `E` | The files to exclude are given as a regex |

- The dialog that `-GREPDLG` opens has the values of `-GKEY=` `-GFILE=` `-GFOLDER=` and so on. When you close the dialog, the values stay as the initial values of the next Grep.
- With `-GOPT=U`, the result is not written into the document of a window but to the standard output of the process that you started. The encoding is that of the document of a result window. When Grep ends, the process ends without a question. Even when another MATSU Editor is running, the start is not passed to it and runs in its own process. When the standard output is not connected (by a redirect or a pipe), nothing is written. Mistakes such as a wrong folder are not shown in a message box but written as one line in the same form as the result. Together with `-GREPDLG`, it is a Grep of the dialog, so nothing is written to the standard output.
- With `-GOPT=C`, when there is no text on the clipboard, the message "There is no valid data in the clipboard!" appears and Grep does not start.

## Options that are read and ignored

These options are read, and then nothing is done with them.

| Option | Reason |
|---|---|
| `-NOWIN` | In SAKURA Editor, it starts a process that is only in the tray. MATSU Editor has neither a tray nor a resident process, and a start without a window would be a process that you can neither see nor end. It opens a window like any other start |
| `-GROUP=` | In SAKURA Editor, it is an internal arrangement to pass the number of the tab group to the child processes that SAKURA Editor itself starts. In MATSU Editor, a group is a window, it has no number, and one process makes them all |
| `-DEBUGMODE` | There is no window that shows `OutputDebugString` (the debug output of Windows). Only the type of the document becomes `output` |
| `H` `X` of `-GOPT=` | The header is always written. The current folder is not changed |

## Differences from SAKURA Editor

- SAKURA Editor reads the command line as one string and splits it at spaces. MATSU Editor reads the arguments one by one, as the OS split them. Put quotes around a file name with spaces. A name with spaces and without quotes is joined by the side that sends the start, so that it becomes something that exists in the working folder.
- When a file name has `* ? " < > |`, on Windows the same message box as in SAKURA Editor appears and the name is not opened. On macOS and Linux, all of these characters can be used, so it is opened.
- Choosing the encoding from the digits in the program name (`ParseKanjiCodeFromFileName`) works when the program of that start opens the files itself (`-CODE=` wins). When the start is passed to a MATSU Editor that is already running, it does not work, because the program name of the passing side does not arrive.
- There is no message box for a file name that is too long (`STR_ERR_FILEPATH_TOO_LONG`). MATSU Editor has no limit for the length of a path.

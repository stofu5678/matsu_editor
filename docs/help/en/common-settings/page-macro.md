<!-- ja: 2e64896672cd1c96 -->
# Common Settings: Macro

Registers up to 50 macros and sets which of them run automatically. How to write and run macros is in the chapter "Using Macros".

A registered macro can be called as `F_USERMACRO_0 + n` from a key, a menu or the toolbar.

## Macro folder and other settings

| Item | Key | Default | Behavior |
|---|---|---|---|
| Macro Folder | `szMACROFOLDER` (`[Folders]`) | Empty | The folder with the files of the macros to register. Choose it with `...` on the right |
| Python Folder | `nMacroPythonDirectory` (`[Macro]`) | Empty | Not available. The macro runtime looks for Python itself (ADR-0007) |
| Ask to cancel after | `nMacroCancelTimer` (`[Macro]`) | 10 seconds (0 to 9999) | When a macro keeps running for this time, asks whether to stop it |

## Registered macros

Each row of the list is one macro (Id 0 to 49). When you select a row, its values appear in the fields below. Edit the fields and press the button **Apply** to put them into the list.

| Field | Behavior |
|---|---|
| Name | Name of the macro |
| Id | Number of the row (0 to 49) |
| File | File of the macro |
| Reload file when Macro is run | When on, the file is read again each time the macro runs |

**File** is a field that you type in, not a list of the files in the macro folder.

## Auto Run

These fields belong to each row. Put them into the list with **Apply**, together with the name and File. The macros of the rows that you check run automatically.

| Item | Behavior |
|---|---|
| After new/open file | Runs the macro automatically after a new document is made or a file is opened |
| After changing Type | Runs the macro each time after the type of the document changes |
| Before saving | Runs the macro before a file is saved |

## When you press OK

`[Macro]`, and `szMACROFOLDER` of `[Folders]`, are written under the lock. The other parts of the file stay as they are.

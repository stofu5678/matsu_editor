<!-- ja: fac04cf30779f928 -->
# About MATSU Editor

Opens a dialog that shows the version, the build and the license of MATSU Editor.

- Function name: `F_ABOUT`
- Menu: Help → About MATSU Editor
- Default key: `Ctrl+Shift+F1`
- Macro: `About()` (no arguments; not recorded in key macros)

## What the dialog shows

- The icon and "MATSU Editor Ver. (version number)"
- The URL of the repository (click it to open it in the default browser)
- "Build:": the kind of build (`release` or `debug`), the OS and the CPU (for example, `release, windows aarch64`)
- "Last Modified:": the date and time when the program file was last written (only when it is known)
- A description: the license, that MATSU Editor is based on SAKURA Editor and rewritten in Rust, that some of its behavior is its own, that parts of the code are ported under the zlib License, and the systems it runs on

## Buttons and keys

| Action | Behavior |
|---|---|
| **Copy** | Puts the lines with the version number, the repository and the build on the clipboard |
| **OK**, `Enter`, `Space`, `Esc` | Closes the dialog |

- While the dialog is open, it receives all keys. They do not reach the document.
- If you run this function again in a window where the dialog is already open, there is still only one dialog.

**Copy** gives text in the following form. The version number, the build and the date are examples; the real text has the current values. The "Last Modified:" line is there only when the date is known.

```
MATSU Editor Ver. 0.1.0
(GitURL https://github.com/stofu5678/matsu_editor)

      Build: release, windows aarch64
      Last Modified: 2026/10/16 12:00:00
```

## Differences from SAKURA Editor

The dialog of MATSU Editor does not have the credits and the build number of SAKURA Editor itself, which are in the dialog of SAKURA Editor. The description was written for MATSU Editor.

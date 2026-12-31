<!-- ja: 66454873c917da09 -->
# Common Settings: Shell

The settings of the shell tabs (a feature only in MATSU Editor). SAKURA Editor does not have this page. It comes after the pages that SAKURA Editor has. How to use the shell tabs is in "Shell" in the chapter "Features Only in MATSU Editor".

The keys are in the `[Terminal]` section (not in `[Common]`).

| Item | Key | Default | Behavior |
|---|---|---|---|
| Command line | `Shell` | Empty | The program to run as the shell and its arguments, in one line, just as you would type them |
| Lines to keep | `ScrollbackLines` | 5000 (0 to 50000) | Number of lines that you can scroll back to |
| Use Option as Meta (macOS only) | `OptionAsMeta` | Off | When on, `Option` with a key sends ESC and that key. When off, it types the character that `Option` gives |

- When the command line is empty, the default shell of the system is used (PowerShell on Windows, the login shell on macOS and Linux)
- On macOS and Linux, `~` and `$HOME` are not expanded
- When a command line cannot be read (for example, a quotation mark is not closed), a note below the box says so. The default shell is then started
- The lines to keep use about 29 MB of memory for 10,000 lines in one tab. OK brings a number outside the range into the range
- The command line and the number of lines are used by the shell tabs that you open afterward. Open tabs stay as they are. **Use Option as Meta** reaches open tabs at once too

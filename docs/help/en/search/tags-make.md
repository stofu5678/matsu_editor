<!-- ja: d29a3dc2a2e19179 -->
<!-- not a name: 上 -->
# Make Tag File

Runs ctags and makes the tag file (`tags`) of a folder.

- Menu: Search → Make Tag File...
- Default key: none
- Macro: `TagMake` (function name `F_TAGS_MAKE`). It is not recorded in key macros

## About ctags

MATSU Editor does not come with ctags (because ctags is under the GPL). It runs the ctags that you installed. ctags is looked for in the folder of the program and in the folders of `PATH`. When it is not found, a message says so.

## Panel

| Item | Meaning |
|---|---|
| Tag Creation Folder | The folder to make the tag file for. **...** chooses it, and **Up** moves one level up |
| Recurse subfolders | Looks in the folders below too (`-R`) |
| Command line options | Your own options for ctags |
| Create | Runs ctags |
| Cancel | Closes the panel without doing anything |

While ctags runs, "Creating the tag file..." and a **Stop** button appear in the same panel. **Stop** stops ctags.

**Up(B)** is `Alt+B`, **Create(O)** is `Alt+O`, and **Cancel(X)** is `Alt+X`. They also work while you are in an input field, and the letter is not typed. **Stop(X)** while ctags runs is `Alt+X` too.

## Behavior

ctags runs in the folder you chose, with `--excmd=n`, `-R` (if the check box is on), the options you wrote, and everything in the folder (`*`). When ctags writes any text, it is shown as an error message. When it fails without any output, a message says so too.

The command line does not go through a shell but is split into words. `*` is made from the list of the folder (names that start with `.` are not included).

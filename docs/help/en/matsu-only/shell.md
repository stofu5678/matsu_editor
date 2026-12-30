<!-- ja: bcd5f7c15e6482b4 -->
# Shell

This runs a shell (terminal) in a tab of its own, separate from the documents of the editor. You can use interactive programs such as PowerShell, zsh and bash inside MATSU Editor.

## How to open it

- Menu: Window → Open Shell Tab
- Function name: `F_SHELL_TAB`
- Macro: `ShellTab()`
- Default key: none. You can assign one in the key assignment settings

Each time you run it, a new shell tab opens next to the tab that you are looking at.

The shell starts in the folder of the document that you were looking at when you opened it. For a document without a file, or when the folder is gone, it starts in the home folder. The size and the color of the text are the same as for the documents of the editor. The font is also the same, but when the font of the editor is not monospaced (Noto Sans JP, Yu Gothic UI and so on), a monospaced font is used instead. The reason is that the shell puts the characters into a grid of the width of a half-width character. With a font of varying widths, an "m" is squeezed and there are gaps around narrow letters. Whether a font is monospaced is decided by measuring the widths of "i", "m", "W", "0" and ".", and not by the fixed-pitch mark in the font settings. The font used instead is the first one in this list that is installed.

| System | Monospaced fonts (from top to bottom) |
|---|---|
| Windows | BIZ UDGothic, MS Gothic, Consolas |
| macOS | Menlo (Hiragino Kaku Gothic for Japanese) |
| Linux | Noto Sans Mono CJK JP, Source Han Code JP, IPAGothic, VL Gothic, DejaVu Sans Mono |

When the font of the editor is monospaced, it is not changed. Which font was used is written in the report that you get when you start the program with the environment variable `MATSU_FONT_DIAGNOSTICS` set.

Just opening the tab sends nothing to the shell.

## Which shell runs

When **Command line** on the **Shell** page of **Common Settings** is empty, the default shell runs.

| System | Default shell |
|---|---|
| Windows | `pwsh.exe` (PowerShell 7) if it is found, otherwise Windows PowerShell |
| macOS | The login shell (through `/usr/bin/login`) |
| Linux | The shell in the environment variable `SHELL`, otherwise the shell in your user account |

The shell gets the environment variables of MATSU Editor, with `TERM=xterm-256color` and `COLORTERM=truecolor` added. The environment of MATSU Editor itself does not change.

> Environment variables that start with `MATSU_` can be seen in the shell too. Do not put secrets (tokens, passwords, API keys) in `MATSU_` variables.

## How to use it

### Keys

In a shell tab, almost all keys go to the program in the shell.

| Operation | Key |
|---|---|
| Paste | `Ctrl+V` (`Cmd+V` on macOS). On Windows and Linux you can also use `Ctrl+Shift+V` |
| Copy | `Ctrl+Shift+C` (`Cmd+C` on macOS) |
| Copy if there is a selection, interrupt if there is none | `Ctrl+C` (Windows and Linux) |
| Go through the scrollback by one line | `Ctrl+Shift+↑` / `Ctrl+Shift+↓` |
| Go through the scrollback by one page | `Ctrl+Shift+PageUp` / `Ctrl+Shift+PageDown` |
| Oldest line / current screen | `Ctrl+Shift+Home` / `Ctrl+Shift+End` |
| Close the tab (macOS only) | `Cmd+W` |

Remember these two points too.

- `Alt` and a letter does not open a menu but goes to the program. To use the menus, choose them in the menu bar with the mouse.
- The keys of the functions in the **Window** group (Next Window, Close Tab and so on) are received by the window even while you look at a shell. However, `F5` (Redraw) and the keys for splitting the view go to the program.

You can also use an IME (for Japanese and other languages) and dead keys. On macOS, if you turn on **Use Option as Meta** in the settings, `Option` and a letter sends ESC followed by that letter.

### Selecting and copying

- Drag to select cells.
- Double-click to select a word, and triple-click to select a line.
- Copying clears the selection. The text goes to the clipboard with the line endings of the system.

### Pasting

When you paste, MATSU Editor does the following.

- It removes control characters other than line breaks and tabs. ESC is removed too, so pasted text cannot smuggle in escape sequences (orders to the terminal).
- When the program asks for "bracketed paste", the pasted text is passed enclosed in marks.
- When the program does not ask for it and you paste several lines, the line breaks would work as Enter. For this reason, you are asked for confirmation before the text is pasted.

### Mouse

- While a program uses the mouse (an editor, `less` and so on), clicks and the wheel go to the program. Hold down `Shift`, and MATSU Editor receives them and selects or scrolls.
- While no program uses it, the wheel goes through the scrollback.
- While a program has switched the screen (the alternate screen), the wheel is sent as arrow keys if the program asks for it.

### Links

Addresses with `http://` and `https://` on the screen open when you click them with `Ctrl` held down (`Cmd` on macOS). Before one opens, you are shown the address and asked for confirmation. Other kinds of addresses (such as `file:`) do not open. The same holds for links that a program makes with OSC 8.

### How the tab looks

- The name of the tab is the title that the program set. If it set none, it is the name of the program of the shell (such as `pwsh` or `zsh`). Control characters and characters that change the order of the text are removed from the title, and it is cut to 128 characters.
- When the shell has ended, "(ended)" is added after the title.
- When the bell rings and you are looking at the tab, the screen flashes briefly. If you are not looking at it, "●" is put before the title, and the system is asked to get your attention (the taskbar flashes on Windows, and the icon in the Dock bounces on macOS). Bells that ring again within 1 second count as one.
- A program may write to the clipboard (OSC 52). It may not read the clipboard.

### Closing

When you close the tab of a running shell, its window or MATSU Editor, you are asked "A shell is running. If you close it, the shell and the programs running in it end. Close it?" The tab of a shell that has ended closes without a question.

## Settings

They are on the **Shell** page of **Common Settings**. They are written to `[Terminal]` in `matsu.ini`.

| Item | Key | Meaning |
|---|---|---|
| Command line | `Shell` | Write the program to run and its arguments as on a command line. Empty means the default shell. If a quotation mark is not closed, the default shell starts. On macOS and Linux, `~` and `$HOME` are not expanded |
| Lines to keep | `ScrollbackLines` | The number of lines kept above the screen. 0 to 50000. The default is 5000. Each tab uses about 29 MB of memory for 10000 lines |
| Use Option as Meta | `OptionAsMeta` | macOS only. The default is off |

The command line and the number of lines are used by the tabs that you open after you press OK. Tabs that are open do not change.

## What is not recorded

- The output of the shell is not kept in a file.
- The scrollback is not saved.
- It is not covered by [Automatic Saving](autosave.md) either. When you close MATSU Editor, the content of the shell does not come back.
- Macros and plugins cannot send text to a shell. Only your key presses, the text that you type and what you paste reach the shell.

## Character width

In the shell, characters that are not clearly full-width or half-width (characters of ambiguous width) take 1 column. This does not follow the setting for documents in the editor (2 columns).

## Differences from SAKURA Editor

SAKURA Editor has nothing that corresponds to the shell tab. This feature is only in MATSU Editor.

<!-- ja: 367b2f1d9e4d17f5 -->
# Sending to Generative AI

This feature passes the selected text (the whole document if nothing is selected) through a generative AI command and puts the answer into the document or into the log tab. You register the destinations on the **Generative AI** page of **Common Settings**. A confirmation window appears before anything is sent, and what was sent and the answer stay in the log tab.

For example, if you register a command that asks for an English translation of the selected text as a destination, the translation is put on the line after the selected text.

This feature is separate from one-liners (ADR-0035). It shares its mechanism with [One-liner](oneliner.md), but it has its own menu, settings page and section of the settings file (`[AI]`). Marks to send to a generative AI that you gave to one-liners in earlier versions are [moved at the start](#move) to `[AI]`.

## Behavior

1. Choose a destination under **Generative AI** → **Send as it is** in the menu. You can also call it with the functions `F_AI_PROMPT_0` to `F_AI_PROMPT_49` and the macros `AiPrompt0()` to `AiPrompt49()`. The selected text is sent as it is, as the prompt (mode a; no instructions are added).
2. The confirmation window appears. At its top it says "The selected text is sent as it is, as the prompt" (if nothing is selected, "The whole document is sent as it is, as the prompt"). Nothing is sent until you press **Send**.
3. An empty folder for the work is created, and the command runs there. The selection (or the whole document if there is none) is passed to the standard input.
4. When the command has ended, the answer is put into the place of the result. What was sent and the answer are recorded in the log tab.

If both the selection and the document are empty, nothing is sent, and the status bar tells you so.

It is the command that you wrote that runs the AI tool. MATSU Editor does not decide which tool runs. It does not come with such a tool, and it does not guide you in installing one.

The text is passed only through the standard input. It is not put on the command line or in an environment variable. Authentication, such as API keys, is left to the tool itself. MATSU Editor never passes or saves a key.

Mode b, which sends with instructions, is described in [the next section](#ask).

## Sending with instructions (mode b) {#ask}

**Generative AI** → **Send with Instructions...** in the menu (function `F_AI_ASK`, macro `AiAsk()`) opens a window. The selected text (or the whole document if there is none) is the material, and the AI works on it according to the instructions that you enter. You can use the same destinations as in mode a. You choose the destination in the window.

The window has the following parts.

- The field for the instructions. It takes several lines. `Enter` is a line break and does not send
- The list of the destinations. The one selected at first is the one that you used last since the program started. If there is none, it is the first in the list. Move to the list with `Tab` and choose with `↑` `↓`. You can also click
- The list of earlier instructions (if there are any). Click one to put it into the field. While the field is empty (or while you have not changed instructions that you put in from the list), you can also go through them with `↑` `↓`. The newest come first. `↓` goes back toward the newer ones, and after the newest one the field is empty again
- The check of what will be sent. It shows the same as the [confirmation window](#confirm) (destination, command, number of characters, number of lines, size, the first 10 lines and the last 5 lines, the warning about lines that look like secrets), in the form that really goes to the standard input. The line numbers are the line numbers in that standard input
- **Send** and **Do not send**

The standard input receives the instructions, an empty line, a line with `---`, and the material, in this order. The instructions are not put in an argument or in an environment variable either.

```text
Instructions (whitespace before and after is removed, line breaks become LF)

---
Material (the selected text; line breaks become LF)
```

- While the instructions are empty (only whitespace, such as spaces, tabs and line breaks, counts as empty too), you cannot press **Send**. It is grayed out, and `Enter` does not send either
- `Esc`, **Do not send** and closing the window send nothing. The command does not run, the document does not change, and the instructions do not go into the history
- If the material is over 100 KB, the focus is on **Do not send** at first. Pressing `Enter` in a hurry does not send. To enter the instructions, go back to the field with `Shift+Tab`
- There is no check box "Do not ask again". This window is also the confirmation, so **Ask before sending** of a destination has no effect on mode b
- `Tab` and `Shift+Tab` move through the field, the list of the destinations, **Send** and **Do not send**, in this order (you cannot type a tab in the field; pasting works)
- The material and the place of the result are the same as in mode a. For a box selection, the material is the text in the box. When the document cannot be edited, destinations that put the result into the document are not shown in the window (those with only the log tab are shown). If there is no destination that can be used, the window does not open, and the status bar tells you so. If both the selection and the document are empty, nothing is sent either, and the status bar tells you so
- The answer goes to the place of the result. When it replaces the text or goes on the next line, one undo brings the document back. The log tab also records the mode (with instructions) and the text of the instructions

### History of the instructions {#ask-history}

**Earlier instructions** in the window holds up to 20 instructions for which you pressed **Send** since the program started, the newest first. The same instructions (the same after the whitespace before and after is removed and the line breaks are made equal) are kept once and move to the newest place.

Instructions can contain parts of a document or personal matters, so the history is kept only in memory. It is not written to `matsu.ini`, to a session file or to a log file. It is gone when you exit MATSU Editor.

The macro `AiAsk()` only opens this window. There is no way to pass the text of the instructions from a macro (a person enters the instructions). If you record it in a key macro, the instructions are not in the recording.

## Menu {#menu}

The right-click menu and the **Tool** menu of the main menu have the submenu **Generative AI**. It comes right after **One-liner**.

| Item | Behavior |
|---|---|
| Send as it is | A submenu with the registered destinations. Choosing one sends the selected text (or the whole document if there is none) as it is, as the prompt (functions `F_AI_PROMPT_0` to `F_AI_PROMPT_49`). If nothing is registered, "(None)" is shown grayed out |
| Send with Instructions... | Opens the [window for the instructions](#ask) (function `F_AI_ASK`, macro `AiAsk()`; mode b) |
| (separator) | |
| Show AI Log | Moves to the tab of the [AI log](#ai-log) (function `F_AI_LOG_SHOW`) |
| Generative AI Settings... | Opens **Common Settings** (function `F_AI_SETTINGS`) at the **Generative AI** page |

- When the document cannot be edited (in View Mode, for example), the destinations under **Send as it is** that put the result into the document (**Replace** and **On the next line**) are grayed out. You can choose the destinations that put the result only into the log tab. The destinations are also grayed out while something else runs (a command or another one-liner).
- **Send with Instructions...** is grayed out when there is no destination that can be used (nothing is registered, or the document cannot be edited and all the destinations put the result into it, and so on), and while something else runs.
- The access keys are `8` for **Generative AI** in the right-click menu and `G` for **Generative AI** in the main menu. In the submenu they are `P` for **Send as it is**, `I` for **Send with Instructions...**, `L` for **Show AI Log** and `S` for **Generative AI Settings...**. On macOS, the names in the menus have no access keys.
- **Show AI Log**, which was in the **One-liner** submenu, has moved here. The name and the number of the function are the same, so it still works where you put it in a key assignment or a menu.
- In the **One-liner** submenu, slots of `[OneLiner]` that still have the mark to send to a generative AI are listed grayed out (see the next section).

The submenu **Generative AI** is added once to menus that were saved before. The right-click menu becomes version 4 and the main menu version 6.

- In the right-click menu it goes after **One-liner**, and in the main menu after **One-liner** in **Tool**. It is not added to a menu from which you deleted **One-liner**.
- The access key is left out if another item at the same level uses it.
- If you delete the submenu after it was added, it does not come back. The menu is saved without it.
- On the **Custom Menu** and **Main Menu** pages of **Common Settings**, this item is shown as a special item (function `F_AI_PROMPT_LIST`).

## The move at the start {#move}

Earlier versions of MATSU Editor kept the destinations for generative AI in the slots of the one-liners, with a mark to send to a generative AI (`AI[nnn]=1` in `[OneLiner]`). Now the destinations are in `[AI]`. If slots with the mark are left in `[OneLiner]`, they are moved to `[AI]` at the start as follows.

1. First they are counted. Whether the number of slots with the mark is not more than the free slots in `[AI]` is checked without changing anything.
2. If they fit, the slots with the mark are copied to the same number in `[AI]` (or to the first free number if that one is in use), with their name, command, place of the result and **Ask before sending**. The same write deletes those slots from `[OneLiner]`. There is only one write. The other sections of the settings file and unknown keys stay as they are. A slot with **Output window** becomes **Log tab only**.
3. If they do not fit, nothing is moved and nothing is deleted. Moving only some of them is not done either, because MATSU Editor does not decide which ones go first.
4. While a slot with the mark is in `[OneLiner]`, it does not run as a one-liner. This keeps it from sending without the confirmation window. It is grayed out in the menu, and if you call it with a key or a macro, the status bar shows "This is a generative AI slot. Move it to the generative AI settings."
5. The status bar tells you at the start (in the same place as the message about settings carried over from an old name, for about 20 seconds; the same text also goes to the standard error). After a move, it gives the number of slots that were moved, and says that key assignments, custom menus, toolbars and macros (`F_ONELINER_n`, `OneLinern()`) that called a moved slot no longer reach it. If the slots did not fit, it says that `[AI]` is full, how many slots could not be moved, and that those slots do not run. This last message appears at every start until there is room.
6. After the move, `[OneLiner]` has no marks, so nothing happens at the next start. If the slots did not fit, make room in `[AI]`, and steps 1 and 2 run at the next start.

MATSU Editor does not rewrite the key assignments, custom menus, toolbars and macros that used a moved slot, so as not to rewrite your data by guessing. If the status bar shows "One-liner n is not registered.", change what called it to the function `F_AI_PROMPT_n` or to **Generative AI** → **Send as it is** in the menu. You can see the numbers of the moved slots in `[AI]`.

If you go back to an old version of MATSU Editor, that version does not know `[AI]`, so you no longer see the moved slots.

If the move was not possible, for example because the settings file cannot be written, the reason is shown in the same place. The slots do not run until they can be moved.

## Registering

Register on the **Generative AI** page of **Common Settings**. You can have up to 50 destinations, with the numbers 0 to 49. The fields of the page are described in [Common Settings: Generative AI](../common-settings/page-ai.md). The main points are these.

- The fields are the name, the Id (the number of the slot), the command, the place of the result, **Ask before sending**, and the template. Write a command that can read the prompt from the standard input, in one line.
- There are three places of the result: **Replace**, **On the next line** (the default) and **Log tab only**. **Log tab only** does not change the document.
- The templates are Claude Code and Codex CLI. They put in a command in a form that limits the tools of the AI and does not leave a record of the conversation.

In the settings file, they are in `[AI]` of `matsu.ini`: `Name[nnn]`, `Command[nnn]`, `Output[nnn]` (0 replaces, 1 is the next line, 2 is only the log tab; the default and any other value are 1) and `AskBeforeSend[nnn]` (0 does not show the confirmation window; the default is 1). Unknown keys stay as they are.

- The flags in the templates are of two kinds. The first kind narrows what the tool can do. For Claude Code, `--tools=` turns off the built-in tools, and `--strict-mcp-config` turns off the tools of MCP servers (such as the connectors of claude.ai). For Codex CLI, `--sandbox read-only` restricts changes to files. It does not turn off the tools: within that restriction, Codex can read files and run commands. The second kind keeps the tool from leaving a history of the conversation (`--no-session-persistence`, `--ephemeral`).
- If the text that you send contains sentences like orders to the AI, the AI may follow them within those restrictions.
- The flags change with the version of the tool. If a command stops working, read the documentation of the tool and correct the command. The template for Claude Code needs 2.0.63 or later (earlier versions do not know `--no-session-persistence` and end with an error).
- If you registered a Claude Code destination with an earlier template (`--tools "" --permission-mode dontAsk`), change it to the form with `--tools=` and `--strict-mcp-config`. With `--tools ""` the tools of MCP servers remain, and in Windows PowerShell 5.1 the empty argument disappears and `--permission-mode` has no effect either. MATSU Editor never rewrites a command that you registered. You can insert the template again on the **Generative AI** page of **Common Settings**.
- A one-liner that you register from **Enter a One-liner and Run** is an ordinary one-liner. It does not become a generative AI destination.
- A destination with the instructions in its command (such as `claude -p ... "Translate this"`) works as it is too. Mode a passes only the material to the standard input.

### Running in PowerShell {#powershell}

The command runs in the same shell as the [shell tab](shell.md). The default on Windows is PowerShell.

- The text is passed as it is to the program in the line that reads the standard input (such as `claude -p ...`). Another statement may come before it, as in `$env:X = "1"; claude -p ...`. This differs from one-liners (in a one-liner you write `$input | ` yourself).
- If a `.ps1` that you wrote reads with `$input`, write it as `$input | ./my-tool.ps1`. A line that starts with `process { ... }` or `param(...)` receives the text line by line as pipeline input. When you pass it with `$input`, the line breaks at the ends of the lines are the ones that PowerShell adds (CRLF on Windows).
- If a tool installed with npm says "running scripts is disabled on this system", write `codex.cmd` instead of `codex`. PowerShell picks `codex.ps1`, and by default Windows does not let it run scripts.

## The confirmation window {#confirm}

This is the window **Confirm before sending to the AI**. It appears inside the editor window and covers the document. While it is open, no keys reach the document.

It shows the following.

- The destination (its name)
- The command that will run
- The number of characters, the number of lines and the size
- The first 10 lines and the last 5 lines of the text to send. Between them it shows "(lines left out: n)". A line is shown up to 200 characters, and longer lines are cut
- If there are lines that look like secrets, a warning about them (see below)
- These two notes: "MATSU Editor cannot check whether the flags of this command really turn off the tools of the AI." and "The check for lines that look like secrets goes by their form. There are also secrets that it cannot find."

| Operation | Behavior |
|---|---|
| Press **Send** | Runs the command |
| **Do not send**, `Esc`, closing the window | Nothing is sent. The command does not run, and the document does not change |
| **Do not ask again (for this destination only)** | Takes effect only when you press **Send**. It turns off **Ask before sending** of this destination. From the next time on, the command runs without the window. If the command or another setting of this number was changed in the settings while the window was open, this is not written |

- `Tab` and `Shift+Tab` move through the check box, **Send** and **Do not send**, in this order. `Space` switches the check box, and `Enter` or `Space` presses the current button.
- If the window cannot be shown because another dialog is open, nothing is sent, and the status bar and the log show "The confirmation window could not be shown, so nothing was sent."
- If you end the window without choosing **Send**, the status bar shows "Not sending to the generative AI, so nothing was sent." The log tab keeps a record that nothing was sent.
- To take back **Do not ask again (for this destination only)**, turn **Ask before sending** on again on the **Generative AI** page of **Common Settings**.
- There is a limit to how much the window reads, so that a large selection does not freeze it. It checks only about the first 4 MiB. When the text is larger, the number of characters is shown as "at least", with the note "The text is large, so only a part at its beginning was checked for lines that look like secrets."

### Large texts

When the text to send is over 100 KB, the window tells you in red. In this case the focus is on **Do not send** at first. Pressing `Enter` in a hurry does not send.

### Warning about lines that look like secrets

If the text has something in the form of an API key or a token, the window shows that line with a part masked. It shows the number of the line and the kind of secret. Up to 20 lines are shown, and for the rest only their number, as "n more". Even with a warning, you decide whether to send. The program does not stop you.

These are the forms that it finds.

| Kind | Form |
|---|---|
| API key | A long string that starts with `sk-` (including `sk-ant-` and `sk-proj-`) |
| GitHub token | `ghp_`, `gho_`, `ghu_`, `ghs_`, `ghr_`, `github_pat_` |
| GitLab token | `glpat-` |
| AWS access key | `AKIA` or `ASIA` and 16 upper-case letters and digits |
| Private key | From `-----BEGIN ... PRIVATE KEY-----` to `-----END` (also `OPENSSH` and PGP keys) |
| Slack token | `xoxb-`, `xoxa-`, `xoxp-`, `xoxr-`, `xoxs-` |
| Google API key | A string that starts with `AIza` |
| Stripe key | `sk_live_`, `rk_live_` |
| JWT | Three parts separated by dots, starting with `eyJ` |
| Bearer token | A long string after `Bearer` |
| Password in a URL | `scheme://user:password@host` |

This check only looks at the form. It does not find secrets in a form that is not listed here. It also looks at the length and at how the characters are mixed, so as not to take ordinary text, Japanese or code for a secret. Check with your own eyes too before you send.

## The folder for the work

A generative AI destination does not run in the folder of the document. An empty temporary folder is created for each run, and it is the working folder (current folder) of the command. The reason is that some AI tools read the settings in the working folder. This way, the tool does not read the files next to the document or the settings of the project on its own.

However, this does not shut off what is outside the folder. The tool can reach files in other places, as far as its own permissions allow.

- The folder is created in the temporary folder of the system. Its name starts with `matsu-ai-`. On Unix-like systems it is created so that only you can enter it.
- When the run has ended, the folder is deleted after the result is put in. It is also deleted after a failure or a stop.
- If it cannot be created, the command does not run, and a message box tells you so.

Ordinary one-liners run in the folder of the document, as before.

## AI log {#ai-log}

This is a read-only tab that lists what was sent to the AI and the answers. The name of the tab is "AI log".

### Opening it

- When you send to a generative AI, the log tab opens if there is none. The focus stays on the document.
- **Show AI Log(L)** in the submenu **Generative AI** moves to the tab. If there is no tab, it opens. The function name is `F_AI_LOG_SHOW`. It is in the right-click menu and in **Tool** of the main menu. On macOS, the name in the menu has no `(L)`.
- There is only one log tab in a window.

The record appears already while the command runs. You see "State: running" and the line of the running command. Here you can see that a command is running in the background.

### What a record has

One run is one record. The newest are at the bottom.

| Item | Description |
|---|---|
| Name, number | The name of the destination and the running number in the log |
| Mode | "a (sent the selected text as it is)" (if nothing was selected, "a (sent the whole document as it is)") or "b (sent with instructions)". When nothing was sent (you chose **Do not send**, the command could not be started, and so on), "a (not sent)" or "b (not sent)" |
| Instructions | Only in mode b. The text of the instructions that you entered |
| Start | The date and time of the start |
| State | Running, or the exit code and the time that it took |
| Command line | The command that ran |
| Input | The text that was sent (in mode b, the whole standard input, with the instructions and the `---` line) |
| Answer (standard output) | The standard output of the command |
| Standard error | The standard error of the command |

- The standard error is not mixed into the answer in the document. It is recorded in the log, and when there is any, it is also shown in the Output Window.
- When you choose **Do not send**, the record says that nothing was sent.
- When the command ends with an exit code other than 0, nothing is put into the document. The standard output, the standard error and the exit code are shown in the Output Window (Claude Code writes reasons such as not being logged in to the standard output). The log also keeps a record.
- A text can have up to 256 KiB. Of a longer text, only the beginning is kept, and the record says that it was cut and gives the original size.
- There can be up to 50 records. Beyond that, the oldest are deleted.
- At the end, the status bar shows "The AI log has what was sent and the answer". If something was cut because of the limit above, it shows "The AI log has only the first part". If the record is gone (you closed the log tab during the run, or the limit on the number of records removed it), it shows "There is no record of this in the AI log."

### Selecting and copying text

You can select and copy the text of the records. If you copy the command line and paste it into a [shell tab](shell.md), you can try the same command yourself.

| Operation | Key (macOS) |
|---|---|
| Copy | `Ctrl+C` (`Cmd+C`) |
| Select All | `Ctrl+A` (`Cmd+A`) |
| Close AI Log | `Ctrl+W` (`Cmd+W`) |

While the log tab is active, the menu bar has only **AI Log(L)**. It contains Copy, Select All and Close AI Log.

### It is not kept

The log is only in memory. It is not written to a file. It is not part of [Automatic Saving](autosave.md) either. It is gone when you close the tab or exit MATSU Editor. Closing the log tab does not ask for confirmation. A command that is running does not stop; only the record of its end is discarded.

### Keys of the window functions

The keys of the window functions, such as Next Window (`Ctrl+Tab`) and Prev Window (`Ctrl+Shift+Tab`), also work while you look at the log. Even with the default settings, which do not show the tab bar, you can go back and forth between the document and the log tab with these two. It is the same as with the shell tab and the preview tab.

## Differences from SAKURA Editor

SAKURA Editor has neither a feature to send to a generative AI nor one-liners. This feature is only in MATSU Editor.

## What is not protected

- The text that you send goes out to the AI service. How the service treats it is a matter between you and its provider. MATSU Editor has no control over any of it.
- MATSU Editor cannot tell whether the tools of the AI tool are really turned off. There may be versions in which the flags of the templates have no effect. Even with the flags, it is not certain that the tool cannot read files other than the document.
- The check for secrets goes by their form.
- Nothing is sent to a terminal (a shell tab). The AI tool runs through a pipe.

<!-- ja: dce411df6cbe2643 -->
# Common Settings: Generative AI

The list of the destinations for sending to generative AI (a feature only in MATSU Editor; ADR-0035). SAKURA Editor does not have this page. It comes after the **One-liner** page, as the last one. How to send is described in [Sending to Generative AI](../matsu-only/ai-send.md) in the chapter "Features Only in MATSU Editor".

The keys are in the `[AI]` section. The page is built like the **One-liner** page: a list of 50 slots, and below it the fields of the slot chosen with Id. Edit the fields and press **Apply** to put them into the list.

## Ideas behind this page

- Mode a sends the selected text (the whole document when nothing is selected) as it is, as the prompt. Mode b sends it with the instructions that you enter.
- The command of a destination must be one that reads the prompt from the standard input. The selected text is passed on the standard input and goes neither into the command line nor into environment variables.
- Every destination can be used in both modes.
- **Ask before sending** works only for mode a. The window of mode b always opens, because you enter the instructions there, and it also serves as the confirmation.

## Fields

| Field | Behavior |
|---|---|
| Name | Name of the destination. It is shown in the menus, the confirmation window and the log |
| Id | Number of the slot (0 to 49) |
| Command | The command to run, written in one line. The shell is the one of the **Shell** page |
| Place of the result | Choose **Replace**, **On the next line** or **Log tab only**. The default is **On the next line**. **Log tab only** does not change the document and shows the answer only in the read-only log tab |
| Ask before sending | When on, a confirmation window opens before sending. The default is on. **Do not ask again** in the confirmation window switches it too |
| Template | Choose **Claude Code** or **Codex CLI** |
| Insert Template | Puts the example of the template into the command and sets the place of the result to **On the next line**. The name becomes the name of the template only when it is empty. **Ask before sending** does not change |

## Templates

The templates have no argument for instructions and read the prompt from the standard input.

| Template | Command that is inserted |
|---|---|
| Claude Code | `claude -p --no-session-persistence --tools= --strict-mcp-config --permission-mode dontAsk` |
| Codex CLI | `codex exec --sandbox read-only --ephemeral --skip-git-repo-check -` |

- Both have flags that limit the tools of the AI (`--tools=` and `--strict-mcp-config` for Claude Code, a read-only sandbox for Codex CLI) and flags that leave no record of the conversation (`--no-session-persistence`, `--ephemeral`). The flags of Claude Code turn the tools off. The read-only sandbox of Codex CLI keeps files from being changed, but does not keep the AI from reading files or running commands.
- What a template must contain can change with the version of the AI tool. The template of Claude Code needs version 2.0.63 or later. You install the tool and sign in to it yourself.
- Insert the template again for destinations that you registered with the earlier template (`--tools ""`). The reason, and what to watch for when it runs in PowerShell on Windows, are in [Sending to Generative AI](../matsu-only/ai-send.md#powershell).
- There is no template for Ollama, because its documentation did not confirm that `ollama run` can write text from a prompt on the standard input. If you want to use it, write the command yourself.

## Values that are not accepted

These are the same as on the **One-liner** page. **Apply** refuses values that cannot be written to the file and shows the reason. While you type, a red note appears below the field. Nothing is cut off.

- Values with a line break
- Names of 64 or more UTF-16 units
- Commands of 1024 or more units
- A name without a command

## When you press OK

`[AI]` is written under the lock. Keys that MATSU Editor does not know stay as they are in the file. Cancel writes nothing. The windows read what was written when they use it, so it takes effect at once.

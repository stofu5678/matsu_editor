<!-- ja: f8860cc3e4cbfb36 -->
# Commands

The `Command` jack runs only when you choose it yourself. It is the safest moment of a plugin. You can run commands from a menu, with a key, or with a toolbar button.

## How to make a command

There are two ways to make a command.

- Write it in `[Command]` of `plugin.def` ([Writing plugin.def](plugin-def.md)).
- Let a running plugin add it with `Plugin.AddCommand` ([What a Handler Can Use](plugin-api.md)).

You can use only the commands of plugins that meet all of these conditions.

- **Enable Plugin Feature** is on in **Common Settings**
- The plugin is registered and enabled
- The files of the plugin are still as they were when you enabled it
- The plugin is of a kind that MATSU Editor can run (no DLL and no VBScript)

When a condition is no longer met, the commands are gone. Commands that were added by a running plugin also disappear when you disable or remove the plugin.

## Where to run a command

| Place | How it appears |
|---|---|
| **Plugin Commands** in the **Tool** menu | A submenu for each plugin, with the commands in it. Only plugins that have commands appear. The submenu uses `Name`, or the folder name if `Name` is missing. Each item uses `C[n].Label`. |
| **Key Assignment** in **Common Settings** | The commands are in the list of the kind **Plugin** |
| **Main Menu** and **Custom Menu** in **Common Settings** | They are in the list of the kind **Plugin** |
| **Toolbar** in **Common Settings** | They are in the list of the kind **Plugin**. The button has the picture of `C[n].Icon`, or the default picture if there is none |

The settings file has a command under the name `<Id of the plugin>/<two-digit number>` (example: `jp.example.hello/01`). This is the same form as in SAKURA Editor. Because of this, key assignments and menu settings are not lost while a plugin is disabled. When you enable it, they work again.

## What happens when you run a command

1. The output panel shows "Command (`<handler>`) of the plugin `<name>` starts".
2. The handler runs. Output such as that of `console.log` goes to the output panel.
3. At the end, the output panel and the status bar show "Ended normally" or another result. After an error, the text of the error is shown too ([Time Limits and Failures](plugin-limits.md)).

When a command cannot run, the status bar shows the reason.

- The conditions are not met: "This plugin command cannot be used now (plugin not enabled or not loaded)"
- Another plugin or a macro is running in the window: "it cannot run while another plugin or a macro is running"
- A file changed: "Stopped because its files changed. Press "Enable" again"
- The handler is in a language that cannot run plugins (any extension except `.js`, `.cjs`, `.mjs`, `.ts`, `.py`, `.rb`, `.php`, `.ps1`, `.pl`, `.el`, `.applescript`, `.lua`, `.mruby` and `.upy`; `.applescript` only on macOS; a plugin with `.vbs` or `.vbe` cannot be enabled): "`<handler>` cannot run. The handler of a plugin must be one of .js, .cjs, .mjs, .ts, .py, .rb, .php, .ps1, .pl, .el, .applescript (only on macOS), .lua, .mruby and .upy"
- A file is not the one you agreed to (it was rewritten after you agreed): "`<file>` is not the file that you agreed to. Press "Enable" again"
- The plugin was stopped after repeated failures: "Stopped because it failed repeatedly. Press "Enable" again to bring it back"

The window does not freeze while a command runs. However, only one plugin can run in a window at a time, and no command of a plugin can run while a macro is running. At present there is no way to stop a command by hand. It stops at the time limit (30 seconds).

Everything that the plugin did to the document can be undone in one step with Undo (the exceptions are in [What a Handler Can Use](plugin-api.md)).

## Test Run on the settings page

**Test Run** on the **Plugin** page of **Common Settings** runs the first command of the selected plugin on the document of the window from which you opened the settings. You can use it after you have enabled the plugin and saved the settings.

If **Enable Plugin Feature** is off, you are told to turn it on and save with **OK**. If you turned it on but have not saved it with **OK**, you are told to save with **OK** first and then try again.

## Differences from SAKURA Editor

- The icon of a command (BMP) appears both on the toolbar and in the menu, as in SAKURA Editor. A file name that points outside the folder is not read.
- Only one plugin can run in a window at a time.
- The commands of a plugin that uses `Plugin.AddCommand` in `EditorStart` appear when a window has been made. Keys and buttons that you saved for them work from then on.

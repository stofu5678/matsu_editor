<!-- ja: 7d19630f71e9e65a -->
# Common Settings: Plugin

Sets whether plugins are used, and manages the list of plugins. What plugins are is described in the chapter "Plugins and Scripting Languages" (ADR-0026).

The keys are in the `[Plugin]` section.

## Parts of the screen

| Item | Key | Default | Behavior |
|---|---|---|---|
| Enable Plugin Feature | `EnablePlugin` | Off | Turns all plugins on or off. When off, **Install Plugin** and **Install ZIP Plugin** cannot be used |
| Open Folder | None | | Opens the folder where plugins are put |
| Install Plugin | None | | Adds the plugin folders found in the `plugins` folder to the list. An added plugin is disabled until you enable it |
| Install ZIP Plugin | None | | Choose a ZIP file, and its contents are unpacked into the `plugins` folder and added to the list. This plugin is disabled too. The rules are in "Installing a ZIP file" below |

The list has 40 slots. For each one, three keys are written: `P[nn].Name` (folder name), `P[nn].Id` and `P[nn].CmdNum`.

When you select a row of the list, the description of the plugin is shown, and these buttons become available according to the state of the row.

| Button | Behavior |
|---|---|
| Enable, Disable | Enables or disables the plugin |
| Test Run | Runs the plugin as a test |
| Remove | Takes the plugin off the list |
| Properties | Opens the dialog for the options of the plugin. Only for plugins that are enabled and have options |
| ReadMe | Opens the ReadMe of the plugin in a new read-only window. Only for plugins that have a ReadMe. The file is `ReadMe.txt` in the folder of the plugin, or `<folder name>.txt` when there is none. It is looked for first in `plugins` of the settings folder and then in `plugins` next to the executable. The encoding is detected automatically |
| Distribution Site | Opens the page where the plugin is distributed |

For plugins that MATSU Editor cannot run (VBScript, DLL), the state says so.

## Installing a ZIP file {#zip}

The ZIP file must contain just one folder, the folder of the plugin, with `plugin.def` directly in it. A ZIP file to which any of these applies is refused, and nothing is written.

- It has no `plugin.def`, `Plugin.Id` is missing, or `Plugin.Id` has characters that cannot be used (the same rules as for adding a plugin)
- It has two or more folders at the top, or files outside the folder
- It contains `..` that leads to a parent folder, paths that start with `/` or `C:`, characters such as `:`, `?` and `*`, reserved names of Windows such as `CON` and `NUL`, or names that end with `.` or a space (refused on every OS)
- It contains links or device files, or the same path twice
- It is encrypted, is ZIP64 or split into several files, or uses a compression method other than "stored" and "deflate"
- It is over a size limit: 64 MiB for the ZIP file, 2000 files, 32 MiB for one file, 128 MiB in total, a path depth of 16

When `plugins` already has a folder with the same name, or the list already has a plugin with the same folder, MATSU Editor asks "Do you want to overwrite it?". Overwriting replaces only the files that are in the ZIP file. Files that are not in it stay. The contents are first unpacked into a temporary folder and moved only when everything was taken out correctly, so a broken ZIP file does not leave incomplete files behind.

## Differences from SAKURA Editor

- MATSU Editor reads ZIP files itself and does not rely on the ZIP folders of the OS as SAKURA Editor does. In return, it checks the contents with the rules above. SAKURA Editor does not check them.
- A plugin added from a ZIP file does not run either until you enable it (adding and enabling are separate).
- The ReadMe opens in a new read-only window of this program, which does not start itself again as SAKURA Editor does (the encoding is detected automatically). It does not depend on the profile (`-PROF=`) or on the tab settings. Even when the ReadMe is already open, it opens read-only in a new window.
- The dialog for the options of a plugin has a **ReadMe** button too. It can be used only when the plugin has a ReadMe file.

The commands of the enabled plugins are listed in the category **Plugin** of the pages **Main Menu**, **Toolbar**, **Key Assignment** and **Custom Menu**.

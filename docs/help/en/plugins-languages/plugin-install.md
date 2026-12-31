<!-- ja: 6793e3448a7812b6 -->
# Installing a Plugin

You put a plugin in place as a whole folder, add it on the **Plugin** page of **Common Settings**, and enable it. The buttons and the list are explained on the page "Common Settings: Plugin" in the chapter "Commands: Options (Common Settings)". This page explains where to put the folder, the confirmation when you enable a plugin, and the detection of changes.

## Steps

1. Put the folder of the plugin in one of the places of "Where to put it" below.
2. On the **Plugin** page of **Common Settings**, turn on **Enable Plugin Feature**. It is off by default.
3. Press **Install Plugin**. For each folder found, you are asked whether to add it.
4. Select the plugin in the list and press **Enable**. Read the confirmation screen and choose **Enable**.
5. Press **OK** in **Common Settings**. Only now is it recorded that the plugin is enabled.

Adding the plugin in step 3 does not make it run. The state in the list is "Added" right after it is added and "Added, enabled" after step 4. When step 5 has recorded it and you open the settings again, the state is "Enabled".

## Where to put it {#place}

The following two `plugins` folders are searched. When both have a plugin of the same name, the first one is used.

1. `plugins` in the same folder as `matsu.ini`
2. `plugins` in the same folder as the program file (when this is the same place as the first one, it counts only once)

**Open Folder** opens the first one, and makes the folder if it does not exist. The option values of a plugin are also written in the first `plugins`, in a file named `<folder name>.ini` ([Plugin Options](plugin-options.md)).

## Adding

**Install Plugin** looks for folders that have a `plugin.def` and are not registered yet. It does not look at these folders:

- Hidden folders (on Windows, those with the hidden attribute; elsewhere, those whose name begins with `.`)
- Folders named `unuse` (upper and lower case are not distinguished)

For each folder found, you choose one of three.

- **Install**. Registers the plugin and shows it in the list.
- **Do not install**. Goes on to the next folder.
- **Cancel**. Stops here.

The question comes with the same information as the confirmation screen (next section).

When a plugin cannot be added, the reason is shown.

| Reason | Text shown |
|---|---|
| There is no `plugin.def` | "The plugin definition file (plugin.def) was not found" |
| There is no `Id` | "Plugin.ID was not found" |
| `Id` has a character that cannot be used | "`"<characters>"` cannot be used in Plugin.ID" |
| `Id` begins with a digit | "Plugin.ID cannot start with a digit" |
| `Id` has 64 or more characters | "Plugin.ID can have up to 63 characters" |
| The folder name has 64 or more characters | "The folder name can have up to 63 characters" |
| All places for plugins (40) are taken | "No more plugins can be registered" |

The characters that cannot be used in `Id` are the space, the tab, `/`, `\`, `,`, `[`, `]`, `*`, `?`, `<`, `>`, `&`, `|`, `;`, `:`, `=` and `"`.

When a plugin with the same `Id` is already registered under another folder name, you are asked "Do you want to overwrite it?". **Yes** uses the new folder. **No** uses the folder that is already registered.

## The confirmation when you enable a plugin

When you press **Enable**, a screen with the following information appears.

- Name, author, version, distribution site, folder
- "It runs:". The jacks that the plugin uses, in words such as "By itself before a file is saved". For a command it is "When you choose it from a menu, the toolbar or with a key".
- The languages used, and the programs that run them
- A warning: "This plugin runs with your rights and without any limits. Enable only plugins from a source that you trust."

A plugin runs with your rights. Nothing locks it in so that it cannot reach outside. The only protections are this confirmation and the detection of changes described next. Enable only plugins that you trust.

If a file of the plugin changes between the moment this screen appears and the moment you press **Enable**, the plugin is not enabled. Press it again.

## Detection of changes

When you enable a plugin, MATSU Editor records the SHA-256 of every file in the folder of the plugin (including the folders below it) in `plugins.ini`.

Before a plugin runs, the folder is compared with the record. If a file was changed, added or removed, the plugin does not run. Its state in the list is "Changed (stopped)". Press **Enable** again and agree again, and it runs.

When files change after you opened the settings, the state in the list is brought up to date with the folder when the **Plugin** page is shown again, and after **Test Run** has refused to run.

- Up to 5000 files and 64 MiB in total can be recorded. A folder that is larger, or that contains a symbolic link, cannot be checked, so the plugin cannot be enabled.
- The file with the option values is outside the folder of the plugin. A change in it is not detected.
- Reading all files again at every call would be slow. When the list of files, their sizes and their modification times are the same as at the last check, the earlier values are used. A file that was rewritten without changing its size and modification time is not noticed. While there is a file that was modified less than 3 seconds ago, the values are not remembered.
- Only a file in the folder of the plugin can be a handler. `..`, absolute paths and links that point outside the folder are refused.

## Disabling and removing

- **Disable** deletes the record. When you press **OK**, the running process of the plugin ends too.
- **Remove** takes the plugin off the list. If you add a plugin with the same `Id` again, it goes back to its old place.
- When you turn off **Enable Plugin Feature** and press **OK**, the processes of all plugins end and no plugin runs after that.

## `plugins.ini` {#plugins-ini}

The record of enabled plugins is written not in `matsu.ini` but in `plugins.ini` in the same folder. This way, copying only `matsu.ini` to another computer does not copy your agreement with it and let plugins run silently. If you copy the whole settings folder, `plugins.ini` is copied too.

```
[Plugin.jp.example.sample]
Enabled=1
Date=2026-10-26
Folder=Sample
File[001]=(SHA-256 of 64 characters) plugin.def
File[002]=(SHA-256 of 64 characters) local/plugin_ja_JP.def
```

The list of plugins itself (the 40 places, and whether the feature is on) is in `[Plugin]` of `matsu.ini`.

## Differences from SAKURA Editor

- Adding and enabling are separate. The confirmation screen appears every time you enable a plugin.
- Changes are detected.
- A plugin can be installed from a ZIP file ([the page of Common Settings](../common-settings/page-plugin.md#zip)). The rules for its contents and the limits are described there. There is also a button that shows the ReadMe.
- Up to 40 plugins can be registered. This is the same as in SAKURA Editor.

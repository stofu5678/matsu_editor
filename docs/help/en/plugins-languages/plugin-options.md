<!-- ja: 55e7fe2b8adebc59 -->
# Plugin Options

A plugin can have values that you can change (options). You edit them in the plugin settings dialog. The handlers of the plugin read them with `Plugin.GetOption`.

## Defining options

Write them in `[Option]` of `plugin.def` ([Writing plugin.def](plugin-def.md)).

```
[Option]
O[1].Section=Hello
O[1].Key=Greeting
O[1].Label=Greeting
O[1].Type=Str
O[1].Default=Hello
```

## Opening the dialog

1. Select the row of the plugin on the **Plugin** page of **Common Settings**.
2. Press **Properties**.

You can use **Properties** only when the plugin is enabled and has one or more options.

The dialog of a plugin without options shows "There are no options that can be set", and **OK** does nothing.

## How to use the dialog

The title is "`<name of the plugin>` Plugin Settings". The list of options (**Item** and **Value**) is at the top. Select one and edit it in **Value** below. The input field depends on the type.

| Type | Input field | Value shown in the list |
|---|---|---|
| `Str` | A text field, up to 1024 characters | The text you typed |
| `Dir` | A text field and a "..." button that selects a folder. The path of the selected folder gets a separator at its end | The text you typed |
| `Bool` | A check box | ☑ for on, ☐ for off |
| `Int` | A number field with the buttons ▲ (increase) and ▼ (decrease) | An integer. The integer at the beginning of the text is used (`12x` becomes 12, `-5` is -5), and text that does not begin with an integer becomes 0 |
| `Sel` | A list of choices | The shown text of the selected choice. A value that matches no choice shows nothing |

- **OK** writes the values of all options to the file, including those you did not change, and closes the dialog. If the file cannot be written, the reason is shown and the dialog stays open.
- **Cancel** closes the dialog without writing your changes. For an option that has no value in the file, the default was already written when the dialog opened.
- The values are written in a separate file outside the plugin (next section). Other lines of the file (values of options that are not in `plugin.def`) are kept as they are.
- You can use this dialog without closing the settings window (it does not block other operations). Only one can be open at a time. When you try to open a second one, the one that is already open comes to the front.

## The file with the values

The values are written in `<folder name>.ini` in the `plugins` folder. The folder name is the name of the folder of the plugin. The place is the first `plugins` of [Installing a Plugin](plugin-install.md#place).

```
[Hello]
Greeting=Hello
```

- The section and the key are those of `O[n].Section` and `O[n].Key`.
- `Bool` is written as `0` or `1`. `Int` is written as an integer.
- For a value that is not in the file, `O[n].Default` is used.
- A handler reads a value with `Plugin.GetOption(section, key)`. The file is read again at every call, so a value that you changed in the dialog is seen from the next call on. You do not have to restart the plugin.
- `Plugin.SetOption(section, key, value)` writes to the file at once.

## Differences from SAKURA Editor

- As in SAKURA Editor, the dialog has the buttons **ReadMe** and **Help**. **ReadMe** can be used only when the plugin has a ReadMe file.

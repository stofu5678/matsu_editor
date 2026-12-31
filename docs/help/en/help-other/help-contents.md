<!-- ja: e6e153f9ea64ffad -->
# Open Help Contents

Opens the help of MATSU Editor in the browser.

- Function name: `F_HELP_CONTENTS`
- Menu: Help → Open Help Contents
- Default key: `Alt+F1` (`Option+F1` on macOS)
- Macro: `HelpContents()` (no arguments; not recorded in key macros)

## Behavior

Opens the contents of the help in the default browser. This is the Japanese help when the language of the screen is Japanese, and the English help for every other language. What is opened is decided in this order.

1. The help that comes with the program (`index.html`; for the English help, the `index.html` in the folder `en` next to it). It is looked for in this order, starting from the place of the program file, and the first one found is used.

   | Place | Package |
   |---|---|
   | `help` in the folder of the program file | The zip and the installer for Windows, the tar.gz for macOS and Linux. In the `.deb` and `.rpm` for Linux, this is a link to `/usr/share/matsu-editor/help` |
   | `Resources/help` one level above the program file | The `.app` for macOS |
   | `share/matsu-editor/help` one level above the program file | The `.deb` and `.rpm` for Linux |

2. If it is not found, the first page of the help published on GitHub Pages is opened.

   ```
   https://stofu5678.github.io/matsu_editor/
   https://stofu5678.github.io/matsu_editor/en/
   ```

   The lower one is the English help. It cannot be opened without a network connection. It has the latest contents of main in the repository, so it may not match your version.

- On every page, **English** and **日本語** in the bar at the top lead to the same page in the other language.
- No question or settings dialog appears in the window. Only the browser opens.
- `F1` and `Ctrl+F1` do not open this help but the external help that you have set ([External HTML Help](ext-html-help.md), [External Help 1](ext-help1.md)).

## The Help button of dialogs

The **Help** button of a dialog looks for the help in the same way and opens the page of that dialog.

| Dialog | Page that opens |
|---|---|
| Common Settings | The explanation of the page that is shown. In the dialog of File Type Settings, the first page of the chapter about File Type Settings |
| File Tree Settings | [File Tree](../search/file-tree.md) |
| Unify Text Color, Unify Background Color | [File Type Settings: Color](../type-settings-window/type-page-color.md) |

The buttons of the other dialogs open the page that explains the dialog in the same way. The page opens at its top and not at a heading inside it (because it has not been checked whether `#heading` reaches the browser).

## Differences from SAKURA Editor

SAKURA Editor opens its own help file (`sakura.chm`) at the page with the contents. The help of MATSU Editor is a set of HTML files that you open in the browser.

<!-- ja: ebbfb75c5c320ced -->
# Common Settings: Window

Sets which parts of the window are shown, the spacing of the ruler and the line numbers, the split window, and the format of the title bar. The keys are in the `[Common]` section.

## Basic Settings

| Item | Key | Default | Behavior |
|---|---|---|---|
| Show Toolbar | `bDispTOOLBAR` | On | Shows the toolbar |
| Show Function Keys | `bDispFUNCKEYWND` | Off | Shows the function key bar |
| Show Status Bar | `bDispSTATUSBAR` | On | Shows the status bar |
| Horizontal Scrollbar | `bScrollBarHorz` | On | Shows the horizontal scrollbar |
| Dark Mode | `bDarkMode` | Off | Not available |
| Menu Icons | `bMenuIcon` | On | Shows icons in the menus |

Showing the tab bar is not on this page. It is on the [Tab Bar](page-tab.md) page.

The button **Window pos & size...** opens a dialog that sets the position and size of windows that you open from then on. They are saved in seven keys.

In this dialog, the letters such as `(D)` after the names of the parts are access keys, which you press together with `Alt`. They choose the radio buttons (in the groups of three for the position and the size, `Tab` stops once, at the button that is chosen, and the arrow keys move and choose within the group). **X pos(X)**, **Y pos(Y)**, **Width(W)** and **Height(G)** move to their input fields (only when the field can be used), and **Close(C)** closes the dialog with `Alt+C`. The field of **Size** with **Normal**, **Maximized** and **(Minimized)** is a drop-down list that can be used only with **Custom Size**. `Tab` stops at it once, and ↑↓ change the choice while the list stays closed (it does not go around at the ends). `F4` or `Alt+↓` opens the list, `Enter` chooses, and `Esc` closes only the list.

## Ruler / Line Numbers

| Item | Key | Default | Behavior |
|---|---|---|---|
| Ruler Height | `nRulerHeight` | 13 (2 to 32) | Height of the ruler |
| Ruler and Text spacing | `nRulerBottomSpace` | 0 (0 to 32) | Space between the ruler and the text |
| Line Number and Text spacing | `nLineNumberRightSpace` | 0 (0 to 32) | Space between the line numbers and the text |

## Split Window

| Item | Key | Default | Behavior |
|---|---|---|---|
| Sync vertical scroll | `bSplitterWndVScroll` | On | The split views move together vertically |
| Sync horizontal scroll | `bSplitterWndHScroll` | On | They move together horizontally |

## Function Keys

These can be used only while the function key bar is shown.

| Item | Key | Default | Behavior |
|---|---|---|---|
| Top, Bottom | `nFUNCKEYWND_Place` | Bottom (Top is 0, Bottom is 1) | Where the bar is placed |
| Buttons per Group | `nFUNCKEYWND_GroupNum` | 4 (1 to 12) | Number of buttons in one group of the bar |

## Language

Choose the language of the menus and messages from a list. At present these are "日本語", "English", "简体中文", "Français", "Español", "한국어", "Português (Brasil)" and "Deutsch". The language changes as soon as you press OK. You do not have to restart the program.

- The [help](../help-other/help-contents.md) opens in Japanese when the language is Japanese, and in English for every other language
- The language that you choose is written to `Language` in `[MATSU]` of `matsu.ini`. It is not written until you choose another language. For the language that is set at the first start, see the page [The Settings File matsu.ini](../intro/settings-file.md#language)
- Saved settings that are the same as the default values of the previous language change to the default values of the new one. These are the formats of the title bar and the tabs, the formats of the date and time, the replacements of **File Name Display**, the names of the print settings, the names of the types, and the names of the items that MATSU Editor added to the main menu. Names that you gave yourself stay as they are. However, a name that you made the same as a default value (for example, a type that you named `Text`) changes as a default value
- These stay in the language in which they appeared: a message on the status bar, messages such as errors in an open dialog, lines in the Output Window, the log of generative AI, Grep results, and open message boxes, input boxes and file dialogs
- The menu that opens when you right-click an input field, and the words in the box for choosing a color, are Chinese when the language is Simplified Chinese, and English for the other languages
- A MATSU Editor that runs in another process uses the new language the next time it starts

## Title Bar

| Item | Key | Behavior |
|---|---|---|
| When Active | `szWinCaptionActive` | Format of the title of the active window |
| When Inactive | `szWinCaptionInactive` | Format of the title of windows that are not active |

Special symbols such as `$F` in the format are expanded, and the result is the title. For the symbols, see the chapter "Specifications and Regex". The default formats are in the code of MATSU Editor (`crate::file_names::title`).

## Differences from SAKURA Editor

- The horizontal scrollbar can be used
- There is no dark mode yet (it is gray)
- The only languages to choose from are Japanese, English, Simplified Chinese, French, Spanish, Korean, Brazilian Portuguese and German

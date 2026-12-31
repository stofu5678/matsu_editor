<!-- ja: 06e3768acd2faff4 -->
# Common Settings: Tab Bar

Sets how the tab bar is shown and how the tabs work. The keys are in the `[Common]` section.

When **Show Tab Bar** is off, the other items cannot be used. The three items below **Operation Mode** can be used only when **Group windows into a tab group** is on too.

| Item | Key | Default | Behavior |
|---|---|---|---|
| Show Tab Bar | `bDispTabWnd` | Off | Shows the tab bar |
| Group windows into a tab group | `bDispTabWndMultiWin` | (the value is inverted) | When on, the windows are gathered into one, and you switch between them with tabs. The value of the key is the opposite of the check box (when the box is checked, the key is 0) |
| After closing last document, open a new blank document | `bTab_RetainEmptyWin` | On | An empty window stays when you close the last tab |
| Closing main window closes only the active file | `bTab_CloseOneWin` | Off | The close button of the window closes only the current tab |
| Open in New Window when started from outside | `bNewWindow` | Off | Files opened from elsewhere open in a new window |
| Display Icons | `bDispTabIcon` | Off | Shows icons on the tabs |
| Fixed Width | `bSameTabWidth` | Off | Gives all tabs the same width |
| Close Btn | `bDispTabClose` | None | Choose **None**, **Always** or **Auto** |
| Font... | `lfTabFont` and others | Not set | Chooses the font of the tabs in the font dialog |
| Sort Tab List | `bSortTabList` | On | Sorts the list of the tabs |
| Multi Line | `bTabMultiLine` | Off | Places the tabs in several rows |
| Position | `eTabPosition` | Top | Choose **Top** or **Bottom** |
| Title | `szTabWndCaption` | The default format in the code (`tabs::caption::DEFAULT`) | Format of the text on the tabs |
| Change tabs using mouse Wheel | `bChgWndByWheel` | Off | Turning the wheel over the tab bar switches the tabs |

- The format of **Title** is expanded in the same way as the title of the window (see the [Window](page-window.md) page)
- The largest and smallest widths of the tabs (`nTabMaxWidth`, `nTabMinWidth`, `nTabMinWidthOnMulti`) are not in the dialog. They are read from the file

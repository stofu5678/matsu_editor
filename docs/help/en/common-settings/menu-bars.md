<!-- ja: e49bb1ae1802801c -->
# Showing and Hiding Bars

The top five items of the **Options** menu show or hide parts of the window. Each time you choose one, it switches between shown and hidden.

| Menu item | Function name | Macro | Default key | Settings key |
|---|---|---|---|---|
| Hide/Show Toolbar | `F_SHOWTOOLBAR` | `ShowToolbar` | `Ctrl+1` | `bDispTOOLBAR` |
| Hide/Show Function Keys | `F_SHOWFUNCKEY` | `ShowFunckey` | `Ctrl+2` | `bDispFUNCKEYWND` |
| Hide/Show Tab Bar | `F_SHOWTAB` | `ShowTab` | None | `bDispTabWnd` |
| Hide/Show Status Bar | `F_SHOWSTATUSBAR` | `ShowStatusbar` | `Ctrl+3` | `bDispSTATUSBAR` |
| Hide/Show Minimap | `F_SHOWMINIMAP` | `ShowMiniMap` | None | `bDispMiniMap` |

None of them takes arguments, and none is recorded in key macros. The settings keys are in the `[Common]` section.

## Behavior

- The toolbar, the function key bar and the minimap switch in all windows at the same time, because the windows follow the settings keys
- Switching the tab bar also changes how the windows are grouped. When **Group windows into a tab group** is on too, showing the tab bar gathers the documents of the open windows into the tabs of this window. When the tab bar is not shown or the grouping is off, each tab becomes a window of its own. The result of the switch is written to `bDispTabWnd`
- The status bar switches only in the current window, and the state that you choose from the menu is kept only for the session. It is written to the file, as `bDispSTATUSBAR`, when you press OK in the **Common Settings** dialog: the state of the window that opened the dialog is written

The same settings are also on the pages [Window](page-window.md) and [Tab Bar](page-tab.md) of **Common Settings**.

## Differences from SAKURA Editor

That the switch of the status bar is not written to the file at once is due to how MATSU Editor is built. SAKURA Editor rewrites the value of the common settings.

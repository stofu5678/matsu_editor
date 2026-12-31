<!-- ja: e5376557badc737a -->
# Preview

This tab shows a document formatted as Markdown or HTML. It opens next to the tab of the original document, and when you edit the document, the view follows.

## How to open it

- Menu: Window → Open Preview in Another Tab
- Function name: `F_PREVIEW_TAB`
- Macro: `PreviewTab()`
- Default key: none. You can assign one in the key assignment settings

It works as follows.

- The preview tab opens next to the tab of the document that you are looking at.
- If that document already has a preview, no new one opens, and you move to that tab.
- Nothing happens if you run it on a preview tab.
- If the document is too large, no tab opens, and you see "Not previewed because it is large (files of up to 2 MiB are shown)."

## What is shown

- Files with the extension `.html`, `.htm` or `.xhtml` are shown as HTML.
- Everything else (Markdown, plain text, documents without a name yet) is shown as Markdown.
- You can switch the format in the menu of the preview (see "The menu of the preview" below).
- At the top there is a line such as "Markdown preview: name of the document".

When you edit the document, the view is updated 0.3 seconds after you stop.

### Size limits

| Size of the document | View |
|---|---|
| Up to 256 KiB | All of it |
| Over 256 KiB, up to 2 MiB | Only the first 256 KiB. The line at the top says "Only the first 256 KiB are shown because it is large" |
| Over 2 MiB | Not shown |

### Images

Of the images in a document, only those given by a path are loaded. The path is absolute or relative to the folder of the document.

The following are not loaded, so that the preview never fetches anything from the network.

- Addresses that start with `http://` or `file://`
- Forms that point to another PC, such as `//host/...` and `\\host\...`
- Images embedded in the document with `data:`

## The menu of the preview

While you look at a preview tab, the menu bar has **Preview**.

| Item | Key | Behavior |
|---|---|---|
| Refresh | `F5` | Reads the document again |
| Back to Source | `Esc` | Moves to the tab of the original document. If you closed that tab, the same file is opened again |
| Show as Markdown | None | Shows the document as Markdown |
| Show as HTML | None | Shows the document as HTML |
| Close Preview | `Ctrl+W` (`Cmd+W` on macOS) | Closes the preview tab |

The keys of the window functions, such as Next Window, Prev Window, moving and closing tabs, and the window list, also work while you look at a preview.

## Differences from SAKURA Editor

SAKURA Editor has no preview tab. This feature is only in MATSU Editor (ADR-0024). It is not the same as **Print Preview** of SAKURA Editor.

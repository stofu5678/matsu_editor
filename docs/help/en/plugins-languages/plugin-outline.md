<!-- ja: 2e85acdfe3affcc3 -->
# Outline

The `Outline` jack leaves the outline analysis to a plugin. The result of the analysis appears in the outline pane.

## How to use it

1. Write a line like `Outline=outline.js` in `[Plug]` of the plugin. Give it a name with `Outline.Label`.
2. Enable the plugin.
3. Open **File Type Settings** for the type of the document. Under **Outline Analysis Method** on the **Screen** page, the names of the plugins (`Outline.Label`) are near the bottom of the list of **Standard Rules**. Choose the one you want.
4. Open the outline analysis.

You can choose only the `Outline` of plugins that can run. When a plugin is disabled or removed, or a change in it is detected, it disappears from the list. The value of a file type that had chosen this plugin is kept. The list shows "(unusable plugin N)" (`N` is the saved value). When you enable the plugin again, you can use it again.

While the plugin cannot be used, the outline of that file type is the standard analysis for text (the one that corresponds to `MakeTopicList_txt`).

## When it is called

The handler is called once for each outline analysis: when you open the pane, when you reload it, and when you move to another document or type. It is not called at every key press. Only the one that you chose in **File Type Settings** is called.

While an outline is being made, no second analysis starts in the same window.

## Writing the handler

The handler reads the document with `Editor` and passes the result to the `Outline` object.

| Call | Description |
|---|---|
| `Outline.AddFuncInfo(line, column, text, info)` | Adds one item. `line` and `column` are counted from 1 |
| `Outline.AddFuncInfo2(line, column, text, info)` | The same. The lower 16 bits of `info` are used as the depth in the tree |
| `Outline.AddFuncInfo3(line, column, text, info, file)` | Adds an item with a file name |
| `Outline.AddFuncInfo4(line, column, text, info, file)` | Treats the depth like `AddFuncInfo2`, and also has a file name |
| `Outline.SetTitle(title)` | The title of the pane |
| `Outline.SetListType(type)` | The form of the display. `100` is a tree, `101` a Tag Jump tree, `200` a class tree, `300` a list. Any other value becomes a list |
| `Outline.SetLabel(info, text)` | The name given to items of the kind `info` |

Arguments that are numbers also accept strings of digits.

This is a sample (the main part of `crates/matsu-plugin/samples/plugins/HelloOutline/outline.js`). It makes a tree of the lines that begin with `#`, with the number of `#` as the depth.

```js
// A line "# a" is at depth 0, "## b" at depth 1.
Outline.SetListType(100); // 100: a tree
Outline.SetTitle('Headings');
const count = Editor.GetLineCount(0);
for (let n = 1; n <= count; n++) {
  const line = Editor.GetLineStr(n).replace(/[\r\n]+$/, '');
  const m = /^(#+)\s*(.*)$/.exec(line);
  if (!m) continue;
  Outline.AddFuncInfo2(n, 1, m[2], m[1].length - 1);
}
```

## When it fails

The time limit is 10 seconds. When the handler throws an exception or exceeds the time, MATSU Editor does not switch to the standard analysis. The pane shows an empty list and the reason.

A large file that is read in ranges of lines has no outline. This is the same as with the standard analysis.

## Differences from SAKURA Editor

- After a failure, MATSU Editor does not switch to the standard analysis. It shows an empty list and the reason.
- A call has a limit of 10 seconds.
- The value of a file type that has chosen an unusable plugin is kept, not deleted. SAKURA Editor shows the first entry of the list and writes that value when you press OK.

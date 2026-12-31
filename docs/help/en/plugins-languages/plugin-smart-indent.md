<!-- ja: c9656061cba0c064 -->
# Smart Indent

The `SmartIndent` jack is called right after a character is typed and leaves the adjustment of the indent to a plugin.

## How to use it

1. Write `SmartIndent=indent.js` in `[Plug]` of the plugin, and give it a name with `SmartIndent.Label`.
2. It is called after a key press, so only a plugin that keeps its process can use it. Write `UseCache=1` in `[Wsh]`, or `Resident=1` in `[Matsu]` ([Writing plugin.def](plugin-def.md)).
3. If you want it to be called for characters other than the line break, write those characters one after the other in `SmartIndent.Chars` of `[Matsu]`.
4. Enable the plugin.
5. Open **File Type Settings** for the type of the document. In **Smart-Indent** under **Indent** on the **Screen** page, choose the name of the plugin.

```
[Wsh]
UseCache=1

[Matsu]
; Besides the line break, call the plugin after "}".
SmartIndent.Chars=}
```

The choice of a plugin that does not keep its process has "(must stay loaded: UseCache=1)" after its name. You can choose it, but it is not called.

## When it is called

- Right after a line break is typed. At that point the indent has already been copied.
- Right after a character written in `SmartIndent.Chars` is typed.
- For no other character.

It is not called in these cases.

- While a macro or a key macro is running. This way the macro does not wait for the plugin at every line break, and the edits that the plugin makes with `Editor` do not mix with the result of the macro.
- While the call of another plugin is running in the window.
- While the plugin has not finished the call for an earlier character. The new call is dropped.

## Behavior

- The command that types the character does not wait for the plugin. The character is already in the document. The plugin runs in another process after that command has ended.
- Characters that you type while the plugin is running go in as usual. No input is lost.
- The handler reads the typed character with `Indent.GetChar()`. For the Enter key it is `"\r"`.
- What the plugin did to the document is one unit of Undo. It is a separate unit from the typed character.
- The operations of the plugin are not recorded in key macros.
- If you type or move the cursor or the selection while the plugin is running, the plugin is stopped there, without a message. What it did until then stays and, as a unit of Undo, ends before your input. A plugin that inserts everything at the end therefore inserts nothing.
- The time limit is 0.5 seconds.

This is a sample (the main part of `crates/matsu-plugin/samples/plugins/SmartIndentJs/indent.js`). At a line break after a line that ends with `{`, it adds four spaces.

```js
// Called after the Enter key and after "}" (SmartIndent.Chars).
const typed = Indent.GetChar();
if (typed === '\r' || typed === '\n') {
  const line = Number(Editor.ExpandParameter('$y'));
  if (line >= 2 && /\{\s*$/.test(Editor.GetLineStr(line - 1))) {
    Editor.InsText('    ');
  }
}
```

## Differences from SAKURA Editor

- SAKURA Editor waits for the end of the plugin at every character typed before it goes on, and the plugin checks by itself whether it was a line break. MATSU Editor calls the plugin only after a line break and the characters of `SmartIndent.Chars`, in another process, after the typing command has ended.
- It is not called while a macro is running. SAKURA Editor calls it.
- There is a limit of 0.5 seconds.
- Only a plugin that keeps its process can use it.

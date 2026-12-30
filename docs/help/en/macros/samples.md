<!-- ja: 2f6a78e37f30c7b9 -->
# Sample Macros

This page has working sample macros for each language. They all do the same work.

1. Add a title line at the start of the document
2. Print the number of lines and the content of each line
3. Select line 3, print it, and replace it with another text
4. Call a function with a wrong argument and catch the error
5. Add a line at the end of the document and go back to the start

The code here is the files in `crates/matsu-plugin/samples/` of the repository themselves. This page includes them, so they are not copies. The comments in the code are in English. The texts that they write are in Japanese.

## How to run them

1. Save a sample in a folder of your own, without changing its extension
2. Open a document to try it on. With the following document of 3 lines (apple, orange, grape), the output is easy to compare. Put a line break after the last line, `ぶどう` (`AddTail` only adds the text at the end of the document and does not add a line break. Without the line break, the last line becomes `ぶどう-- マクロの終わり --`)

```
りんご
みかん😀
ぶどう
```

3. Choose **Run a Macro by Name...** in the **Tool** menu, and choose the file that you saved

The output of the script appears in the output panel.

## Result

With the 3 lines above, the document becomes as follows (this result was written from reading the code).

```
# サンプルマクロ 😀
りんご
みかん😀 (置き換えました)
ぶどう
-- マクロの終わり --
```

The output panel shows the following: the number of lines and the file name, the lines, the selection, and the error. The document has no title, so the file name is `(無題)` ("untitled", a text of the sample).

```
行数: 4 ファイル: (無題)
1: # サンプルマクロ 😀
2: りんご
3: みかん😀
4: ぶどう
選択: みかん😀 / IsTextSelected = 1
エラー: -32602 ...
```

- Details of the output (such as the spaces between items) vary a little with the `print` of the language
- `...` in the last line is the reason of the error. Its text depends on the language. `-32602` is the number for "invalid argument"
- The tests check that the document starts with `# サンプルマクロ`, that `みかん😀` is still there, and that something is printed

## Points to note in the code

- Line numbers and columns count from 1. `MoveCursor(3, 1, 0)` moves to the start of line 3. `MoveCursor(3, 1000, 1)` moves to the end of line 3 while selecting (the column is too large, so it is the end of the line)
- `GetLineStr(line)` returns the line with the line break (`\n`) at its end. Remove the line break to print it
- The argument `0` of `GetLineCount(0)` is a value that is not used. Always pass 0
- `InsText` replaces the selection if there is one

## Lua

There is no sample file for Lua in `samples/` yet. The same work looks like this in Lua.

```lua
Editor.GoFileTop()
Editor.InsText("# sample macro\n")

local count = Editor.GetLineCount(0)
print("lines:", count)
for i = 1, count do
  print(i .. ": " .. Editor.GetLineStr(i):gsub("\n$", ""))
end

-- Select line 3 and replace it.
Editor.MoveCursor(3, 1, 0)
Editor.MoveCursor(3, 1000, 1)
Editor.InsText("replaced")

-- An error response is an error that pcall can catch.
local ok, err = pcall(Editor.GetLineStr, "not a number")
if not ok then
  print("error:", err.code)
end

Editor.AddTail("-- end --\n")
Editor.Jump(1)
```

This code is only written here and is not tested.

## Python

- Extension: `.py`
- You install it: Python
- It runs with `python3` (`python` on Windows).

```python
{{#include ../../../../crates/matsu-plugin/samples/sample.py}}
```

## JavaScript (Node.js)

- Extension: `.mjs`
- You install it: Node.js
- The extension is `.mjs`. It runs as an ES module.

```javascript
{{#include ../../../../crates/matsu-plugin/samples/sample.mjs}}
```

## JavaScript (QuickJS, bundled)

- Extension: `.js`
- You install it: nothing
- It runs without installing anything. There is no `require`.

```javascript
{{#include ../../../../crates/matsu-plugin/samples/sample.js}}
```

## TypeScript

- Extension: `.ts`
- You install it: Node.js (22.18 or later in the 22 series, 23.6 or later in the 23 series, any version from 24 on)
- Node.js removes the types and runs the code. The types are not checked. Syntax that does not work by only removing the types, such as `enum`, is an error.

```typescript
{{#include ../../../../crates/matsu-plugin/samples/sample.ts}}
```

## Ruby

- Extension: `.rb`
- You install it: Ruby

```ruby
{{#include ../../../../crates/matsu-plugin/samples/sample.rb}}
```

## mruby (bundled)

- Extension: `.mruby`
- You install it: nothing
- It is a small Ruby that is bundled.

```ruby
{{#include ../../../../crates/matsu-plugin/samples/sample.mruby}}
```

## PHP

- Extension: `.php`
- You install it: PHP
- Call the functions as static methods of the class `Editor`.

```php
{{#include ../../../../crates/matsu-plugin/samples/sample.php}}
```

## PowerShell

- Extension: `.ps1`
- You install it: PowerShell 7 or Windows PowerShell 5.1
- Use the variable `$Editor`. The execution policy does not apply (the macro runs as text and not as a file).

```powershell
{{#include ../../../../crates/matsu-plugin/samples/sample.ps1}}
```

## Perl

- Extension: `.pl`
- You install it: Perl 5.14 or later
- Call the functions in the form `Editor->Name(...)`. The script is read as characters (the same as with `use utf8`), and the output is UTF-8.

```perl
{{#include ../../../../crates/matsu-plugin/samples/sample.pl}}
```

## Emacs Lisp

- Extension: `.el`
- You install it: Emacs 30 or later
- It runs with `emacs -Q --batch`. The functions of Emacs itself, such as `insert`, do not act on the document. Use the functions that start with `editor-`. The top-level expressions are read one by one, so an error shows the line where its expression starts.

```elisp
{{#include ../../../../crates/matsu-plugin/samples/sample.el}}
```

## AppleScript

- Extension: `.applescript`
- You install it: nothing, but it runs only on macOS
- Call the functions with `editorCall("Name", {arguments})`. In a `tell` block, write `my editorCall(...)`.

```applescript
{{#include ../../../../crates/matsu-plugin/samples/sample.applescript}}
```

## MicroPython (bundled)

- Extension: `.upy`
- You install it: nothing
- It is a small Python that is bundled. You can use `json` `math` `struct` `collections`, but it cannot handle files.

```python
{{#include ../../../../crates/matsu-plugin/samples/sample.upy}}
```

## More samples

- Samples that run SQL (`sample_db.py`, `sample_db.mjs`, `sample_db.php`) are in the same folder
- Samples of plugins (`HelloCommands` and others) are in `crates/matsu-plugin/samples/plugins/`

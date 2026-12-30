<!-- ja: f8730d8ebc688b58 -->
# Moving from VBScript

Some users of SAKURA Editor have macros written in VBScript (`.vbs`). MATSU Editor does not run VBScript. Rewrite the macros in a language that MATSU Editor runs.

This guide has the steps for the rewriting and tables of what corresponds to what. The examples were written for this guide.

## Why it does not run

- VBScript is a language that Microsoft plans to phase out. It runs only on Windows, and it is not settled how long it can be used. For new work, MATSU Editor supports only languages that also run on other systems (ADR-0025 (`docs/adr/0025-script-languages.md`))
- When you choose a `.vbs` file, you get the error "the extension of a macro must be one of .mac, .mjs, ..."
- In the list on the **Plugin** page of **Common Settings**, a plugin written in VBScript shows "VBScript cannot be used"

You can go on using the `Editor` functions that you know. What changes is the language around them.

## Steps

1. **Choose a language**. Lua, JavaScript (`.js`), MicroPython (`.upy`) and mruby (`.mruby`) run at once, with nothing to install.
   If you already have Python or Node.js, you can also choose `.py` or `.mjs`. To read and write files, an external language (Python, Node.js, Ruby, PHP and so on) is the safe choice. MicroPython cannot handle files
2. **Decide the extension and create the file**. `Editor` is there from the start, so no preparation such as `CreateObject` or `require` is needed
3. **Rewrite the statements one by one**. Use the tables below
4. **Run it with "Run a Macro by Name..."**. If there is an error, look at the line number in the output panel and correct the macro

## Tables

### Calling `Editor`

| VBScript | Rewritten |
|---|---|
| `Editor.InsText "abc"` (no parentheses) | `Editor.InsText("abc")` (with parentheses; in Ruby you can leave them out) |
| `x = Editor.GetLineCount(0)` | `x = Editor.GetLineCount(0)` (Lua, Python, Ruby), `const x = ...;` (JavaScript) |
| `Editor.MoveCursor 3, 1, 0` | `Editor.MoveCursor(3, 1, 0)` |
| Names and arguments of the functions | The same, as in the tables of the macro functions (name, arguments, return value) |

The names of the functions are the same as in SAKURA Editor. The number and the types of the arguments are also the same as in its tables. Pass a number for a number argument and a string for a string argument. If you pass a string that is not a number (such as `"not a number"`) for a number argument, you get an `EditorError`. SAKURA Editor converts the value to the type of the argument before it uses it (`VariantChangeType` in `CMacro::HandleFunction`).

### Words and syntax

| VBScript | Lua | JavaScript | Python |
|---|---|---|---|
| `Dim a` | `local a` | `let a;` | (no declaration) |
| `s = "a" & "b"` (joins strings) | `s = "a" .. "b"` | `s = "a" + "b"` | `s = "a" + "b"` |
| `If a = 1 Then ... End If` | `if a == 1 then ... end` | `if (a === 1) { ... }` | `if a == 1:` |
| `For i = 1 To n ... Next` | `for i = 1, n do ... end` | `for (let i = 1; i <= n; i++) { ... }` | `for i in range(1, n + 1):` |
| `Do While condition ... Loop` | `while condition do ... end` | `while (condition) { ... }` | `while condition:` |
| `Chr(10)`, `vbLf` | `"\n"` | `"\n"` | `"\n"` |
| `Len(s)` | `utf8.len(s)` | `s.length` | `len(s)` |
| `Mid(s, 2, 3)` (3 characters from the 2nd) | `mid(s, 2, 3)`, the function below | `s.substr(1, 3)` | `s[1:4]` |
| `InStr(s, "a")` (the position found, counted from 1; 0 if there is none) | `s:find("a", 1, true)` (`nil` if it is not found; the position is in bytes) | `s.indexOf("a")` (counted from 0; -1 if there is none) | `s.find("a")` (counted from 0; -1 if there is none) |
| `UCase(s)` | `s:upper()` | `s.toUpperCase()` | `s.upper()` |
| `Trim(s)` | (`s:match("^%s*(.-)%s*$")`) | `s.trim()` | `s.strip()` |
| `CStr(n)` | `tostring(n)` | `String(n)` | `str(n)` |
| `WScript.Echo x` | `print(x)` | `console.log(x)` | `print(x)` |
| `On Error Resume Next` | `pcall(...)` | `try { ... } catch (e) { ... }` | `try: ... except EditorError as e:` |

- A Lua string is a sequence of UTF-8 bytes. `#s`, `s:sub` and `s:find` count bytes, not characters, which makes a difference for Japanese text. Use `utf8.len` and `utf8.offset`, which count characters. `Editor.InsText` does not accept a string that was cut in the middle of a character
- To do the work of `Mid` in Lua, use a function that allows for going past the end of the string. `utf8.offset` returns `nil` when it points outside the range, so subtracting from it directly is an error.

```lua
local function mid(s, start, len)
  local n = utf8.len(s)
  if start > n then return "" end
  local last = math.min(start + len - 1, n)
  return s:sub(utf8.offset(s, start), utf8.offset(s, last + 1) - 1)
end
```

- VBScript counts the positions of characters from 1. JavaScript and Python count from 0. Lua counts from 1. The line numbers and columns of the `Editor` functions count from 1 in every language
- Change `'` for comments to `--` (Lua), `//` (JavaScript) or `#` (Python, Ruby)
- MATSU Editor has no `WScript.Echo`. To write to the output panel, use `print` or `console.log` of the language

### What is not `Editor`

| VBScript | In MATSU Editor |
|---|---|
| `MsgBox "..."` | The function `MessageBox` (pass the text and a number for the kind of box; it returns the button that was pressed as a number). For a box with only an OK button you can also use `InfoMsg`, `WarnMsg` and `ErrorMsg` |
| `WScript.*` | Not provided. Use `print` and the like, as above |
| `CreateObject("Scripting.FileSystemObject")`, `CreateObject("WScript.Shell")` and other parts of Windows | Not provided. Handle files with the standard features of an external language (`open` of Python, `fs` of Node.js and so on) |
| `InputBox(message, title, initial value)` | The function `InputBox`. Its arguments are the message, the initial value and the maximum length, in this order; there is no argument for the title. It returns an empty string when it is canceled |

## Example of a rewrite

This macro numbers the lines. It puts `1: `, `2: ` and so on at the start of each line of the document.

The original macro in VBScript:

```vb
' Number the lines.
Dim count, i, text
count = Editor.GetLineCount(0)
For i = 1 To count
  text = text & i & ": " & Editor.GetLineStr(i)
Next
Editor.SelectAll
Editor.InsText text
```

Rewritten in Lua:

```lua
-- Number the lines.
local count = Editor.GetLineCount(0)
local text = ""
for i = 1, count do
  text = text .. i .. ": " .. Editor.GetLineStr(i)
end
Editor.SelectAll()
Editor.InsText(text)
```

Rewritten in JavaScript (`.js`):

```javascript
// Number the lines.
const count = Editor.GetLineCount(0);
let text = '';
for (let i = 1; i <= count; i++) {
  text += i + ': ' + Editor.GetLineStr(i);
}
Editor.SelectAll();
Editor.InsText(text);
```

Rewritten in Python (`.py`):

```python
# Number the lines.
count = Editor.GetLineCount(0)
text = ""
for i in range(1, count + 1):
    text += str(i) + ": " + Editor.GetLineStr(i)
Editor.SelectAll()
Editor.InsText(text)
```

In a document with the two lines `apple` and `orange`, the result is the two lines `1: apple` and `2: orange`.

### What to watch for

- `GetLineStr` returns the line with the line break at its end. SAKURA Editor returns the line break of the document (`\r\n` in a CR LF document). MATSU Editor returns it as `\n`. To use the line without its line break, remove only `\n`
- The examples above join the line breaks too, so the lines stay separate. However, the line breaks of a CR LF or CR document also become `\n`. If the last line of the document has no line break, the last line of the result has none either
- In an empty document, `GetLineCount(0)` is 0. The loop does not run at all
- Always run a rewritten macro on a test document first. There you can check that the result is the same as with the original macro, and that `Undo` (`Ctrl+Z`) brings the text back

<!-- ja: 9e39135177c05d55 -->
# Open C/C++ Header/Source with Same Name

Opens the header that belongs to the current C/C++ source, or the source that belongs to the current header.

- Menu: Search → Open C/C++ Header/Source with Same Name
- Default key: `Ctrl+Shift+C`, `Ctrl+Shift+H`
- Macro: `OpenHfromtoC` (function name `F_OPEN_HfromtoC`)

## Behavior

A file with the same name and another extension is looked for in the same folder, and the one that is found is opened.

| Extension of the current file | Extensions looked for (in this order) |
|---|---|
| `.c` `.cpp` `.cxx` `.cc` `.cp` `.c++` (source) | `.h` `.hpp` `.hxx` `.hh` `.hp` `.h++` |
| `.h` `.hpp` `.hxx` `.hh` `.hp` `.h++` (header) | `.c` `.cpp` `.cxx` `.cc` `.cp` `.c++` |

- Upper case and lower case in extensions are not distinguished.
- The file opens in a new window with the same encoding as the current document. If it is already open, its window comes to the front.
- When the document has no file or is not C/C++, or when the other file does not exist, the status bar shows "There is no corresponding header (source) file".
- The cursor position before the file opens is put on the stack of [Tag Jump](tag-jump.md), so **Tag Jump Back** returns to it.

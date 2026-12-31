<!-- ja: 9d283cc71ec2484f -->
# Direct Tag Jump

Looks up the selected text (or the word at the cursor) in the tag files (`tags`, made by ctags) and moves to its definition.

- Menu: Search → Direct Tag Jump
- Default key: none
- Macro: `DirectTagJump` (function name `F_DIRECT_TAGJUMP`)

## Behavior

In a document without a name (except a window with Grep results), the current folder of the program is taken as the folder of the document, and the tag files are looked for from there. You do not have to save the document first. In a window with Grep results, this kind of lookup is not possible. Nothing is looked up either when there is no word to look up. In both cases the status bar shows "Tag Jump is not possible".


1. Tag files are files named `tags`. They are looked for in the folder of the document and then in the folders above it, one by one. The **Depth** column of the list shows how many levels up the file was found.
2. If there is one candidate, the cursor jumps to it. If there are several, you choose one in the list panel.
3. The position before the jump is put on the stack of [Tag Jump](tag-jump.md), so **Tag Jump Back** returns to it.

Whether the next tag file is searched too is set with **Search Tag file** on the **Search** page of **Common Settings**.

| Choice | Meaning |
|---|---|
| Don't search next file | Looks only in the first tag file |
| If hit, don't search next file | Looks in one file after another until something is found (the default of Direct Tag Jump) |
| Search next file | Looks in all tag files |

## List of candidates

The columns are Keyword, Depth, Line, Type, File Name and Notes. The most likely candidate is selected at first. The list shows 50 candidates at a time, and **Previous** and **Next** change the page. Choose with `Enter`, a double-click or **Jump**, and cancel with `Esc` or **Cancel**.

You can also press **Previous(P)**, **Next(N)**, **Jump(J)** and **Cancel(X)** of the list with `Alt` and the letter.

## Tag files that can be read

The output of ctags (`keyword<TAB>file<TAB>line;"<TAB>type<TAB>notes`) and the form with only a line number are read. Line numbers are needed, so ctags must be run with `--excmd=n` ([Make Tag File](tags-make.md) does so). Even a large tag file is not read as a whole.

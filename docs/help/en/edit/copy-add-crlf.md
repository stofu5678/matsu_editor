<!-- ja: d32c613fcb950e31 -->
# Copy Adding Line Breaks at Wraps

Copies text with line breaks added where the lines are wrapped on the screen.

## How to run it

- Menu: Edit → Copy Adding Line Breaks at Wraps
- Key: no default assignment
- Macro: `CopyAddCRLF()`
- Function name: `F_COPY_ADDCRLF`

## Behavior

- This is the same operation as [Copy](copy.md), but a line break is added at the end of each line that is cut by a wrap and at the end of the last line. When you copy a selection, it is a line break with the line ending of the document. When there is no selection and the line with the cursor is copied, it is CRLF, whatever the line ending of the document is.
- The document does not change.
- These line breaks are not added when you copy a box selection.

If you turn on **Add line breaks at wraps when copying** on the **Editing** page of **Common Settings**, the normal **Copy** and **Cut** work in this way too (it is off by default).

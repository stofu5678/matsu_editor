<!-- ja: 1ccf1c43d662e35e -->
# File Type Settings: Screen

On this page you set the name and the extensions of the type, the wrapping, the spacing of characters and lines, the tabs, the indent, the outline analysis, the font and the line breaking rules. The keys are in `[Types(N)]` of `matsu.ini`. For the set `nInts`, see the table in [File Type Settings...](type-settings.md).

## Name and extensions

| Item | Key | Behavior |
|---|---|---|
| Name | `szTypeName` | Name of the type in the list. Up to 63 units of UTF-16 |
| File Ext | `szTypeExts` | Extensions of the file names that get this type. Separate them with spaces, `;` or `,`. Wildcards (`*` `?`) can be used too. Up to 63 units |

For the type "Default", these two cannot be changed. How a file name leads to a type is explained in "How the type of a document is chosen" of [File Type Settings...](type-settings.md).

## Layout

| Item | Key | Behavior |
|---|---|---|
| Line Wrap Method | `nTextWrapMethod` | **Don't Wrap** (0), **Wrap at Set Column** (1), **Wrap at Window Edge** (2) |
| Wrap Width | 2nd of `nInts` | Number of columns for **Wrap at Set Column**. 10 to 10240 |
| Letter spacing | 3rd of `nInts` | Dots between characters. 0 to 64 |
| Line spacing | `nLineSpace` | Dots between lines. -128 to 128 |
| TAB Width | 4th of `nInts` | Width of a tab (in columns). You can enter 1 to 64, but when it is saved, it is kept between 2 and (wrap width - 2) |
| TAB Symbol | `bTabArrow` | How a tab is shown. **Character** (0), **Short Arrow** (1), **Long Arrow** (2) |
| Characters of the TAB symbol | `szTabViewString` | Characters shown at the position of a tab with **Character**. Up to 8 characters. You cannot type here with the other ways |
| Insert SPACE | `bInsSpace` | When on, the `Tab` key inserts spaces instead of a tab character |
| TSV mode | 12th of `nInts` | **Normal** (0), **TSV** (1), **CSV** (2) |

- With **TSV**, the tab character separates the fields, and the fields are shown with aligned widths. With **CSV**, the comma is the separator and a tab is 1 column. With **Normal**, a tab goes to the next position of **TAB Width**.
- The arrows are drawn with characters (→ and ─), not with lines.
- When the advance width of the characters does not match the columns, the text is placed character by character at the positions of the columns.

## Indent

| Item | Key | Behavior |
|---|---|---|
| Auto-Indent | `bAutoIndent` | When you break a line, the new line takes over the blanks at the start of the line before |
| Full-Width Spaces Too | `bAutoIndent_ZENSPACE` | Full-width spaces count as blanks of the indent too |
| Smart-Indent | `nSmartIndent` | **None** (0), **C/C++** (1), or one that a plugin added |
| Other Indent Chars | `szIndentChars` | Characters that count as indent besides the blanks. Up to 63 units |
| Wrapped Line Indent | `nIndentLayout` | Where a wrapped line starts. **None** (0, at the left edge), **tx2x** (1, after the last tab of the first line), **Logical Line Start** (2, after the blanks at the start of the line) |
| Trim blanks at line end on Enter | `bRTrimPrevLine` | When you break a line, the blanks at the end of the line before are deleted |

- Which characters count as blanks for **Logical Line Start** depends on **Full-Width Spaces Too** and **Other Indent Chars**.
- The details of the smart indent **C/C++** are set on the [Support page](type-page-support.md).

## Outline Analysis Method

| Item | Key | Behavior |
|---|---|---|
| Standard Rules | `nDefaultOutline` | The outline analysis uses the rule chosen in the list |
| Rule File | `nDefaultOutline` (12) and `szOutlineRuleFilename` | The outline analysis uses a file of rules. Choose the file with the browse button |

The list of **Standard Rules** has C/C++, C, C++, PL/SQL, Java, COBOL, Perl, Assembler, Visual Basic, Python, Erlang, WZ Hierarchy Text, HTML, XML, TeX and Text. When enabled plugins add outline analyses, their names follow. When a plugin can no longer be used, "(unusable plugin N)" is shown and the value is not changed.

When you choose **Rule File**, the list shows its first item, and the number that is saved is 12 (the file). When you switch to **Standard Rules**, the first item of the list (C/C++) is chosen. You can choose `*.rul`, `*.rule` and `*.txt` as the rule file. A file below the folder of the settings file is saved with its path relative to that folder.

## Type-Specific Font

| Item | Key | Behavior |
|---|---|---|
| Enable | `bUseTypeFont` | When on, documents of this type are drawn with the font chosen here instead of the font of the common settings |
| Font... | A series of keys that start with `lf`, and `nPointSize` | Opens the dialog to choose the font |

- You can only turn **Enable** off. To turn it on, choose a font with **Font...** (it is turned on automatically when you choose one).
- **Font...** starts from the font of this type when it is in use, and from the font of the common settings when it is not.
- The name and the size of the chosen font are shown beside the button. Nothing is shown when it is not in use.

## Line Breaking Rules

| Item | Key | Behavior |
|---|---|---|
| ASCII Word Wrap | 10th of `nInts` | Lines are not wrapped in the middle of an English word |
| Hang line breaks | `bKinsokuRet` | The line break at the end of a line may be placed beyond the wrap width |
| Hide hanging characters | `bKinsokuHide` | Characters that stick out (hang) are not shown. Can be used only when **Hang line breaks** or **Hang punctuation** is on |
| Hang punctuation | `bKinsokuKuto` and `szKinsokuKuto` | The characters in the field on the right may be placed beyond the wrap width. The initial value of the field is `、。，．､｡,.` |
| Cannot start a line | `bKinsokuHead` and `szKinsokuHead` | The characters in the field on the right are not placed at the start of a line |
| Cannot end a line | `bKinsokuTail` and `szKinsokuTail` | The characters in the field on the right are not placed at the end of a line |

The fields for characters take up to 199 units (UTF-16).

## Differences from SAKURA Editor

- This page has no gray parts that "cannot be used".
- Details of the drawing (arrows drawn with characters, text placed character by character at the columns) follow the way MATSU Editor draws.
- The lists of the smart indent and the outline analysis also have the items that plugins added (plugins of MATSU Editor). The number of a plugin that can no longer be used stays in the settings file, and "(unusable plugin N)" is shown. SAKURA Editor shows the first item and overwrites the number with **OK**.

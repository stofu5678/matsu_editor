<!-- ja: 7886f126655234fb -->
# Common Settings: Format

Sets the formats used when the date and time are inserted, the heading marks of the outline, and the quotation character. MATSU Editor uses all of them. The keys are in the `[Common]` section.

## Date Format

| Item | Key | Default | Behavior |
|---|---|---|---|
| Standard, Custom | `nDateFormatType` | Standard (0). Custom is 1 | The field for the format below can be used only with **Custom** |
| Format | `szDateFormat` | `M'/'d'/'yyyy dddd` | Format of the date. `F_INS_DATE` (**Ins. Date**) uses it |

The default formats depend on the display language. The values in the table above and in the one below are those of English.

## Time Format

| Item | Key | Default | Behavior |
|---|---|---|---|
| Standard, Custom | `nTimeFormatType` | Standard (0). Custom is 1 | The field for the format below can be used only with **Custom** |
| Format | `szTimeFormat` | `hh':'mm':'ss' 'tt` | Format of the time. `F_INS_TIME` (**Ins. Time**) uses it |

The sample field of SAKURA Editor (the current date and time in the format) is not in the dialog of MATSU Editor.

## Heading Marks

| Key | Default | Behavior |
|---|---|---|
| `szMidashiKigou` | A row of full-width digits, brackets, `第`, `一` and so on | The characters that mark a line as a heading when they are at its start, in the outline of text |

The default list is `DEFAULT_HEADING_MARKS` of `matsu-outline`.

## Quotation Character

| Key | Default | Behavior |
|---|---|---|
| `szInyouKigou` | `> ` (greater-than sign and a space) | The characters that **Copy Selected Lines as Quotation** (`F_COPYLINESASPASSAGE`) puts at the start of each line |

`F_SET_QUOTESTRING` changes the quotation character only for this run of the program. The dialog shows that value. **OK** does not return it to the earlier one, but saves it in the settings file.

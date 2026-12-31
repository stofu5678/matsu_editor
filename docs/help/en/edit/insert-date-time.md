<!-- ja: f9a9cff4d750f291 -->
# Insert Date and Insert Time

Inserts the current date or the current time at the cursor. When there is a selection, it replaces the selection. With a box selection, it goes into each selected line.

| Function name | Menu | Key | Macro | What is inserted |
|---|---|---|---|---|
| `F_INS_DATE` | Edit → Insert → Ins. Date | `Alt+;` | `InsertDate()` | Today's date |
| `F_INS_TIME` | Edit → Insert → Ins. Time | `Alt+:` | `InsertTime()` | The current time |

On macOS, `Alt` is the `Option` key. For conflicts with the characters typed while holding `Option`, see ADR-0008.

## Format

The format is set in **Date Format** and **Time Format** on the **Format** page of **Common Settings**. With **Standard**, the following formats are used (those of the English screen; each display language has its own). They are the same as the initial formats of SAKURA Editor.

| Function | Standard format | Example of the output |
|---|---|---|
| Date | `M'/'d'/'yyyy dddd` | `10/15/2026 Thursday` |
| Time | `hh':'mm':'ss' 'tt` | `09:05:07 AM` |

With **Custom**, the format you write there is used.

## Differences from SAKURA Editor

- **Standard** in SAKURA Editor is the date and time format of the regional settings of Windows. MATSU Editor does not have those regional settings, so **Standard** uses the formats above instead.

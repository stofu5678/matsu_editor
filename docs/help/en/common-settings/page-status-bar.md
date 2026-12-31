<!-- ja: 51a4ea76d6d25e3c -->
<!-- not a name: 選択文字数 -->
# Common Settings: Status Bar

Sets how the status bar shows the character code and the column. The keys are in the `[Statusbar]` section (not in `[Common]`).

When you press OK, the status bars of all windows are drawn again at once.

## Character Code

| Item | Key | Default |
|---|---|---|
| Display Character Code as Unicode when using SJIS, Latin1, etc. | `DispUnicodeInSjis` | Off |
| Display Character Code as Unicode when using JIS | `DispUnicodeInJis` | Off |
| Display Character Code as Unicode when using EUC | `DispUnicodeInEuc` | Off |
| Display Code Point when using UTF-8, CESU-8 | `DispUtf8Codepoint` | On |
| Display Code Point for Surrogate Pair | `DispSurrogatePairCodepoint` | On |

These choose how the code of the character at the cursor is shown. In the encodings whose items are on, it is shown as the Unicode value (code point).

## Character Count

| Item | Key | Default |
|---|---|---|
| Display Selected Character Count in Bytes (high load, not recommended) | `DispSelectCountByByte` | Off |
| Display Column by Character Count | `DispColByChar` | Off |

The item for the selected character count is not recommended because of its high load. The note on the screen says so too. The function that switches it for the time being is [Character Count Method](menu-count-mode.md).

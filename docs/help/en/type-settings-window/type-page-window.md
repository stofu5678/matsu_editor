<!-- ja: 5d99b0e421b37721 -->
# File Type Settings: Window

On this page you set the encoding and the line ending of new documents, the IME, the icon of the window, how the line numbers are shown, and the background image. The keys are in `[Types(N)]` of `matsu.ini`.

## Default Encoding

| Item | Key | Behavior |
|---|---|---|
| Line Ending | `eDefaultEoltype` | Line ending of new documents. **CR+LF** (1), **LF (UNIX)** (2), **CR (Mac)** (3), **NEL** (4), **LS** (5), **PS** (6) |
| BOM | `bDefaultBom` | New documents get a BOM. Can be used only for an encoding that can have a BOM |
| Encoding | `eDefaultCodetype` | Encoding of new documents. **SJIS**, **EUC-JP**, **Latin1**, **UTF-16**, **UTF-16BE**, **UTF-8**, **CESU-8** |
| CP | | When you turn it on, the list **Code page** below can be used. Once it is on, it cannot be turned off again |
| Code page | `eDefaultCodetype` | When **CP** is on, choose the encoding by the number of its code page |
| Give Priority to CESU-8 at Auto-Detection | `bPriorCesu8` | When the encoding is detected automatically, a file that can be read both as UTF-8 and as CESU-8 is opened as CESU-8 |

- When you change **Encoding**, **BOM** changes to the default of that encoding (with or without).
- These settings are used for new documents, and for files whose encoding or line ending cannot be fully detected. The value that the settings file has for the type comes first. When there is none, the value of "Default" is used, and when that is missing too, the default of MATSU Editor (UTF-8, no BOM, and the standard line ending of the OS).
- When you save with **OK**, a key whose value you did not change stays out of the settings file (so that the line ending keeps following the OS).
- The list of the code pages has only those that MATSU Editor has a conversion table for. OEM code pages such as 437 and 850, and those without a table such as ISO-2022-KR, cannot be chosen. This gives the same result on every OS, without the conversion functions of Windows.

## IME State at Editor Startup

| Item | Key | Behavior |
|---|---|---|
| ON/OFF | Lower 2 bits of `nImeState` | **Don't Set** (0), **Turn On** (1), **Turn Off** (2) |
| IME Input Mode | Upper bits of `nImeState` | **Default** (0), **Full-Width** (1), **Full-Width Hiragana** (2), **Full-Width Katakana** (3), **No Conversion** (4) |

- When a document is opened and its window is the one in use, the IME is set as chosen here. This happens once for each document.
- These two work only on Windows (because it is the only OS where an application can control the IME, through IMM32). On macOS and Linux they are gray, and the reason is shown beside them.

## Window Settings

| Item | Key | Behavior |
|---|---|---|
| Use Document Icon | `bUseDocumentIcon` | The icon of the window is the icon of the kind of file that is open |

It works only on Windows. On macOS and Linux it is gray. The icons of the tabs are set with **Display Icons** on the **Tab Bar** page of Common Settings.

## Line Number Display

| Item | Key | Behavior |
|---|---|---|
| Wrapped Lines | 8th of `nInts` | Each wrapped line gets a line number (`0`) |
| Whole Lines | 8th of `nInts` | Each line up to a line break gets a line number (`1`) |
| Digits | `nLineNumWidth` | Smallest number of digits of the line number area. 2 to 11 |

## Line Number Delimiter

This is the mark between the line numbers and the text.

| Item | Key | Behavior |
|---|---|---|
| None | 9th of `nInts` (0) | Nothing is put there |
| Vertical Line | 9th of `nInts` (1) | A vertical line is drawn |
| Other | 9th of `nInts` (2) and `cLineTermChar` | The one half-width character in the field on the right is put there. You can type in the field only with **Other** |

## Background Image

| Item | Key | Behavior |
|---|---|---|
| File | `bgImgPath` | The image file. `*.bmp`, `*.jpg`, `*.jpeg`, `*.png`. A relative path is looked for from the folder of the settings file, and then from the folder of the program |
| Placement | `bgImgPos` | **Top left** (0), **Top right** (1), **Bottom left** (2), **Bottom right** (3), **Center** (4), **Top center** (5), **Bottom center** (6), **Center left** (7), **Center right** (8) |
| Offset X, Offset Y | `bgImgPosOffsetX`, `bgImgPosOffsetY` | How far the image is moved to the right and down (in pixels). -99999 to 99999 |
| Repeat X, Repeat Y | `bgImgRepeartX`, `bgImgRepeartY` | Repeat the image horizontally and vertically (the spelling of the keys, `Repeart`, is the one of SAKURA Editor) |
| Scroll X, Scroll Y | `bgImgScrollX`, `bgImgScrollY` | When the text scrolls horizontally or vertically, the image moves with it |
| Transparency | `bgImgOpacity` | 0 to 255. At 0 the image is visible, and at 255 the image is invisible. The file has the opacity (255 minus this value) |

The background image is drawn by the part of MATSU Editor that draws the text.

## Differences from SAKURA Editor

- The two settings of the IME and the document icon work only on Windows. On the other systems they are gray, and the reason is shown on the screen (because the OS does not let an application control them).
- The list **Code page** does not have the code pages installed in Windows, but only those that MATSU Editor has a conversion table for.
- The title of the dialog that chooses the file for **Background Image** is MATSU Editor's own (SAKURA Editor has none).

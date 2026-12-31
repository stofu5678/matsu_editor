<!-- ja: 57d6e4e10f498e8c -->
# Macro Functions (4): Other

A table of the functions that compare version strings and that find the document type of a file extension. The common rules are at the [start of this chapter](index.md).

- "Recorded in key macros" is "No" in all rows.

## Table

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `CompareVersion` | 1 version A (string), 2 version B (string) | Number | Compares two version strings. 0 if they are equal, a positive number if A is newer, a negative number if B is newer. | No | No difference. Use only the sign (the size of the number has no meaning). |
| `IsCurTypeExt` | 1 extension (string) | Number | 1 if the type of the document is the type of that extension, 0 if not | No | Without a settings file, the lists of extensions of the built-in types are used (`IsSameTypeExt("cpp", "txt")` is 0) |
| `IsSameTypeExt` | 1 extension 1 (string), 2 extension 2 (string) | Number | 1 if the two extensions belong to the same document type, 0 if not | No | Same as above |

## How versions are compared

`CompareVersion` divides a version string into 4 parts and compares them.

- A part is a run of up to 2 digits. The 3rd digit starts the next part.
- The separators are `.`, `-`, `_` and `+`. Separators and characters without a digit are skipped.
- Omitted parts count as 0. What comes after the 4th part is not read.
- The word before a part puts it before or after the official version (`1.0a` < `1.0` < `1.0pl`).

| Word before the part | Place |
|---|---|
| Starts with a character that is not a digit (and is none of the words below) | First of all |
| `a`, `alpha` (only lower case) | Before the official version, after the row above |
| `b`, `beta` (only lower case) | After `alpha` |
| `r`, `R`, `rc` (`rc` in any mix of upper and lower case) | After `beta` |
| No word | The official version |
| `p`, `pl` (only lower case) | After the official version |

- The idea is the same as that of `version_compare` in PHP.

## How the document type is found

- The extension is looked up, as a file name, in the field **File Ext** of each document type.
- If the settings file (`matsu.ini`) has no settings of types, the lists of extensions of the built-in types are used.

<!-- ja: 1837d46473cc8555 -->
# Common Settings: Backup

These settings keep a copy of the original file when you save. The keys are in the `[Common]` section.

A backup is made by copying the existing file before the file is written.

## Basics

| Item | Key | Default | Behavior |
|---|---|---|---|
| Create backup during save | `bBackUp` | Off | The other items of this page can be used only when this is on |
| Confirm before creating | `bBackUpDialog` | On | Asks before a backup is made |
| Throw backup file into Recycle Bin | `bBackUpDustBox` | Off | Moves the backup that was made to the Recycle Bin. On drives that are not local it is not moved |
| Create in specific folder | `bBackUpFolder` | Off | Makes the backups in a folder that you set |
| Only for Files on Removable Media | `bBackUpFolderRM` | Off | Uses the specific folder only for files on drives that are not local (such as removable media). Other files are backed up where the original file is. On Linux, network file systems, disks whose `removable` in `/sys` is 1 and disks connected to a USB bus (USB hard disks and SD card readers, also below LVM or encryption) count as removable. On macOS, removable disks are not recognized (this would need IOKit), and only network drives count as not local |
| Folder Name | `szBackUpFolder` | Empty | The folder of the item above. It can be used only when **Create in specific folder** is on |

## Names of the backup files

When **Detailed Settings** is off, choose one of these four.

| Choice | `nBackUpType` | Resulting name |
|---|---|---|
| Save once as .bak | 1 | `file.bak` |
| Save repeatedly as .b00-.b98 | 3 | `file.b00` to `file.b98` |
| Append backup date/time to file name | 2 | The date and time are added |
| Append date/time of the previous save to file name | 4 | The date and time of the previous save are added |

- **Retain original extension** can be used only with the first and second choices. It keeps the original extension in the name. This check box has no key of its own and corresponds to 5 and 6 of `nBackUpType` in SAKURA Editor
- **Number of backups (1-99)** (1 to 99, default 10) can be used only with the numbered names. Its key is the low 16 bits of `bBackUpType2_Opt2`
- For the names with a date, choose which of **Yr**, **Mth**, **Day**, **Hr**, **Min** and **Sec** go into the name. The key is the bits of `bBackUpType2_Opt1`

## Detailed Settings

| Item | Key | Behavior |
|---|---|---|
| Detailed Settings | `bBackUpPathAdvanced` | When on, the name of the backup is decided by a format instead of the four choices above |
| Format of the detailed settings | `szBackUpPathAdvanced` | The string of the format |
| Use date/time when saving file, Use date/time from previous file update | `bBackUpType2_Opt4` | Chooses the date and time used for `%Y` and the like |

These symbols can be used in the format.

| Symbol | Meaning |
|---|---|
| `$0` | File name without the extension (`report` for `/work/report.txt`) |
| `$1` to `$9` | Name of the folder 1 to 9 levels up (`$1` of `/work/report.txt` is `work`) |
| `*` | Extension |
| `%Y` `%m` `%d` | Year, month, day |
| `%y` | Last 2 digits of the year |
| `%H` `%M` `%S` | Hour, minute, second |
| `%%` | The character `%` |

## Differences from SAKURA Editor

- The extension starts at the last `.` of the file name. When the `.` is the first character of the name (`.bashrc`), the file counts as having no extension
- `*` and `?` in the format of the detailed settings are replaced only in the part that the format makes, not in the folder part before it
- On macOS and Linux, a backslash `\` in the setting is treated as `/`
- The field for the format of **Detailed Settings** does not follow at once when you change the other parts. It is made when the dialog opens and when you press OK

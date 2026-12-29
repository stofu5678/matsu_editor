### What MATSU Editor writes by itself into `matsu.ini` and into documents: default names and formats.
###
### These texts are compared with what is in the settings file: when the language changes, a value that is still the
### default of the old language becomes the one of the new language (`settings/language_defaults.rs` in `matsu-config`).
### A text that is changed here is a value of the user in every file that was written before.
###
### The texts are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 0a3554f28f356a86747349e20652bb4a3ff25c23), the string table of sakura_lang/sakura_rc_en-US.rc, and were
### changed: "MATSU's own" marks the texts that Sakura does not have.
###
### zlib License
###
### Copyright (C) 2018-2022, Sakura Editor Organization
###
### This software is provided 'as-is', without any express or implied
### warranty.  In no event will the authors be held liable for any damages
### arising from the use of this software.
###
### Permission is granted to anyone to use this software for any purpose,
### including commercial applications, and to alter it and redistribute it
### freely, subject to the following restrictions:
###
### 1. The origin of this software must not be misrepresented; you must not
###    claim that you wrote the original software. If you use this software
###    in a product, an acknowledgment in the product documentation would be
###    appreciated but is not required.
### 2. Altered source versions must be plainly marked as such, and must not be
###    misrepresented as being the original software.
### 3. This notice may not be removed or altered from any source distribution.

## The words in the titles of the windows and the tabs. The code puts them into the format, so none may have a `$`.

defaults-title-output = Output
defaults-title-modified = (Update)
defaults-title-view-mode = (View mode)
defaults-title-read-only = (Read only)
defaults-title-recording = [REC Key macro]
defaults-title-tab-grep = [Grep]
defaults-title-tab-output = [Output]

## The formats of the date and the time, in the letters of `GetDateFormat` and `GetTimeFormat` of Windows

defaults-date-format = M'/'d'/'yyyy dddd
defaults-time-format = hh':'mm':'ss' 'tt

## What stands for the folders in 「ファイル名表示」

defaults-folder-desktop = Desktop\
defaults-folder-documents = My Documents\
defaults-folder-cache = IE Cache\
defaults-folder-temp = TEMP\
defaults-folder-shared-desktop = Shared Desktop\
defaults-folder-shared-documents = Shared Documents\
defaults-folder-app-data = App Data\

## The print settings, the document types, the backup and the dictionaries of the keyword help

defaults-print-setting = Print settings { $number }
defaults-type-basic = Default
defaults-type-text = Text
defaults-type-assembler = Assembler
defaults-type-batch = MS-DOS batch file
defaults-type-rich-text = Rich text
defaults-type-ini = Ini file
defaults-type-numbered = Set { $number }
defaults-backup-recycle-bin = (Recycle Folder)
defaults-dictionary-not-found = <Could not find dict file>
defaults-menu-new-node = Please edit

## MATSU's own: a document type and the submenus of the main menu

defaults-type-shell = Shell script
defaults-menu-oneliner = One-liner
defaults-menu-ai = Generative AI
defaults-menu-ai-plain = Send as it is

## MATSU's own: the names in a date and a time, which Sakura Editor asks Windows for. The first letter of the last two
## stands for them where the format has one `t`.

defaults-weekday-sunday = Sunday
defaults-weekday-monday = Monday
defaults-weekday-tuesday = Tuesday
defaults-weekday-wednesday = Wednesday
defaults-weekday-thursday = Thursday
defaults-weekday-friday = Friday
defaults-weekday-saturday = Saturday
defaults-weekday-short-sunday = Sun
defaults-weekday-short-monday = Mon
defaults-weekday-short-tuesday = Tue
defaults-weekday-short-wednesday = Wed
defaults-weekday-short-thursday = Thu
defaults-weekday-short-friday = Fri
defaults-weekday-short-saturday = Sat
defaults-month-january = January
defaults-month-february = February
defaults-month-march = March
defaults-month-april = April
defaults-month-may = May
defaults-month-june = June
defaults-month-july = July
defaults-month-august = August
defaults-month-september = September
defaults-month-october = October
defaults-month-november = November
defaults-month-december = December
defaults-month-short-january = Jan
defaults-month-short-february = Feb
defaults-month-short-march = Mar
defaults-month-short-april = Apr
defaults-month-short-may = May
defaults-month-short-june = Jun
defaults-month-short-july = Jul
defaults-month-short-august = Aug
defaults-month-short-september = Sep
defaults-month-short-october = Oct
defaults-month-short-november = Nov
defaults-month-short-december = Dec
defaults-time-am = AM
defaults-time-pm = PM

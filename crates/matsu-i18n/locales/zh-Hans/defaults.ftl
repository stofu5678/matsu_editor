### What MATSU Editor writes by itself into `matsu.ini` and into documents: default names and formats.
###
### These texts are compared with what is in the settings file: when the language changes, a value that is still the
### default of the old language becomes the one of the new language (`settings/language_defaults.rs` in `matsu-config`).
### A text that is changed here is a value of the user in every file that was written before.
###
### The texts are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_lang/sakura_rc_zh-CN.rc, and were
### changed: the access keys are the letters of the Japanese texts, and the punctuation, the blanks and the values have
### the form of MATSU Editor (docs/translation.md). "MATSU's own" marks the texts that Sakura does not have.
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

defaults-title-output = 输出窗口
defaults-title-modified = (更新中)
defaults-title-view-mode = (查看模式)
defaults-title-read-only = (只读)
defaults-title-recording = [录制 按键宏]
defaults-title-tab-grep = [Grep]
defaults-title-tab-output = [输出]

## The formats of the date and the time, in the letters of `GetDateFormat` and `GetTimeFormat` of Windows

defaults-date-format = yyyy'年'M'月'd'日' dddd
defaults-time-format = HH':'mm':'ss

## What stands for the folders in 「ファイル名表示」

defaults-folder-desktop = 桌面\
defaults-folder-documents = 我的文档\
defaults-folder-cache = IE缓存\
defaults-folder-temp = 临时文件\
defaults-folder-shared-desktop = 共享桌面\
defaults-folder-shared-documents = 共享文档\
defaults-folder-app-data = 应用程序数据\

## The print settings, the document types, the backup and the dictionaries of the keyword help

defaults-print-setting = 打印设置 { $number }
defaults-type-basic = 默认
defaults-type-text = 文本
defaults-type-assembler = 汇编语言
defaults-type-batch = MS-DOS批处理文件
defaults-type-rich-text = 富文本
defaults-type-ini = INI文件
defaults-type-numbered = 设置{ $number }
defaults-backup-recycle-bin = (回收站)
defaults-dictionary-not-found = <未找到词典文件>
defaults-menu-new-node = 请编辑

## MATSU's own: a document type and the submenus of the main menu

defaults-type-shell = Shell脚本
defaults-menu-oneliner = 单行命令
defaults-menu-ai = 生成式 AI
defaults-menu-ai-plain = 原样发送

## MATSU's own: the names in a date and a time, which Sakura Editor asks Windows for. The first letter of the last two
## stands for them where the format has one `t`.

defaults-weekday-sunday = 星期日
defaults-weekday-monday = 星期一
defaults-weekday-tuesday = 星期二
defaults-weekday-wednesday = 星期三
defaults-weekday-thursday = 星期四
defaults-weekday-friday = 星期五
defaults-weekday-saturday = 星期六
defaults-weekday-short-sunday = 周日
defaults-weekday-short-monday = 周一
defaults-weekday-short-tuesday = 周二
defaults-weekday-short-wednesday = 周三
defaults-weekday-short-thursday = 周四
defaults-weekday-short-friday = 周五
defaults-weekday-short-saturday = 周六
defaults-month-january = 一月
defaults-month-february = 二月
defaults-month-march = 三月
defaults-month-april = 四月
defaults-month-may = 五月
defaults-month-june = 六月
defaults-month-july = 七月
defaults-month-august = 八月
defaults-month-september = 九月
defaults-month-october = 十月
defaults-month-november = 十一月
defaults-month-december = 十二月
defaults-month-short-january = 1月
defaults-month-short-february = 2月
defaults-month-short-march = 3月
defaults-month-short-april = 4月
defaults-month-short-may = 5月
defaults-month-short-june = 6月
defaults-month-short-july = 7月
defaults-month-short-august = 8月
defaults-month-short-september = 9月
defaults-month-short-october = 10月
defaults-month-short-november = 11月
defaults-month-short-december = 12月
defaults-time-am = 上午
defaults-time-pm = 下午

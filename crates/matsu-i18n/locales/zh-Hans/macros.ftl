### The texts of the macros and of the plugins: the messages, the dialogs, and the panel with the output.
###
### The texts are from Sakura Editor (https://github.com/sakura-editor/sakura, commit
### 48db6c7c25e2d98bdf47baab201826b4da8c7303), sakura_lang/sakura_rc_zh-CN.rc, and were
### changed: the access keys are the letters of the Japanese texts, and the punctuation, the blanks and the values have
### the form of MATSU Editor (docs/translation.md).
### A text that is not here yet is shown in English.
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

## Texts of Sakura Editor

# $path: the file; $reason: the error of the system
macro-cannot-write = 无法创建宏文件。{ $path }: { $reason }
# A macro of the settings. $number: its number; $file: its file
macro-registered-failed = 宏 { $number } ({ $file }) 执行失败。
# Why a ZIP file of a plugin is not installed, as the plugin-zip texts below
plugin-zip-unreadable = 无法访问 ZIP 文件（{ $reason }）
# The question after a macro has run for some time, with common-box-cancel and macro-continue
macro-running = 正在执行宏

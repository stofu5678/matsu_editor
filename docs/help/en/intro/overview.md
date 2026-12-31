<!-- ja: 6569bd8d76b24aed -->
# Overview

MATSU Editor is a text editor that brings the feel of SAKURA Editor to macOS, Windows and Linux. It is written in Rust, and you can use it under either the MIT License or the Apache License 2.0.

It is a separate project from SAKURA Editor. The source code (zlib License) and the help (GNU Free Documentation License) of SAKURA Editor serve as references for its specification. No text of that help is copied.

## What it can do

- You can edit with the same menus, function names and default key assignments as in SAKURA Editor
- The settings are saved in `matsu.ini`, which has the same format as the `sakura.ini` of SAKURA Editor ([The Settings File matsu.ini](settings-file.md))
- You can search and replace with regexes that follow those of SAKURA Editor (Onigmo)
- You can write macros and plugins. The languages for macros include Lua, JavaScript, Ruby and Python
- You can open files without a fixed limit on their size. Very large files are read part by part
- It runs on Windows, macOS and Linux

There are also features only in MATSU Editor, such as shell tabs, previews, automatic saving of unsaved documents, and working with databases. SAKURA Editor does not have them.

## Supported environments

| OS | CPU | Packages |
|---|---|---|
| Windows | x64, ARM64 | Installer, zip |
| macOS | ARM64 (Apple silicon) | `.dmg`, tar.gz |
| Linux | x64, ARM64 | `.deb`, `.rpm`, tar.gz |

[Installing and Starting](install.md) explains how to install it.

## Current state

The functions of SAKURA Editor are being added one after another, and some are not there yet. [Differences from SAKURA Editor](differences.md) sums up what is missing. Each page describes how its function works now.

## How to read this help

- The names of menus and functions are the ones you see on the English screen of MATSU Editor. On the Japanese screen, the names are the same as in SAKURA Editor
- Keys are written like `Ctrl+S`
- Each page of the Japanese help ends with the evidence for what it says. The English pages leave it out

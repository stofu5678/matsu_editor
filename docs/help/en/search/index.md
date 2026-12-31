<!-- ja: c7f4c0463902492d -->
# Commands: Search

This chapter describes the functions in the **Search** menu. They find and replace text, search several files (Grep), move to lines, functions and tags, and find the differences between two documents.

| Menu | Page |
|---|---|
| Find... | [Find](search.md) |
| Next / Prev | [Find Next and Find Previous](search-next-prev.md) |
| Replace... | [Replace](replace.md) |
| Toggle Search Marker | [Toggle Search Marker](search-mark.md) |
| Jump to Initial Search Start Position | [Jump to Initial Search Start Position](search-start-pos.md) |
| Incremental Search | [Incremental Search](incremental-search.md) |
| Bookmark | [Bookmark](bookmark.md) |
| Grep... | [Grep](grep.md) |
| Grep Replace... | [Grep Replace](grep-replace.md) |
| Jump to Line... | [Jump to Line](jump.md) |
| Outline Analysis... | [Outline Analysis](outline.md) |
| File Tree | [File Tree](file-tree.md) |
| Tag Jump / Tag Jump Back | [Tag Jump](tag-jump.md) |
| Direct Tag Jump | [Direct Tag Jump](direct-tag-jump.md) |
| Tag Jump by Keyword... | [Tag Jump by Keyword](keyword-tag-jump.md) |
| Make Tag File... | [Make Tag File](tags-make.md) |
| Open C/C++ Header/Source with Same Name | [Open C/C++ Header/Source with Same Name](open-header-source.md) |
| File Compare... | [File Compare](compare.md) |
| DIFF Differences... / Next Difference / Prev Difference / Reset All Differences | [DIFF Differences](diff.md) |
| Matching Bracket Search | [Matching Bracket Search](bracket-pair.md) |

## What they have in common

- The input fields of Find, Replace, Jump to Line and Grep are in a panel inside the editing window, not in a separate window. Only one can be open at a time, either a search panel or the Grep panel.
- Each window remembers its search conditions (the search text and the options). **Next** and the like search with the conditions used last.
- How to write the search text (regex) is explained in the chapter "Specifications and Regex".
- The only search that uses Migemo (a library that finds Japanese text from Latin letters) is the incremental search ([Incremental Search](incremental-search.md)). You install the library and its dictionary.

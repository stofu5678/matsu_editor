<!-- ja: a051ee922de26e21 -->
# Features Only in MATSU Editor

This chapter collects the features of MATSU Editor that SAKURA Editor does not have.

| Page | What it does |
|---|---|
| [Shell](shell.md) | Runs a shell (terminal) in a tab of its own, separate from the editor |
| [Preview](preview.md) | Shows Markdown and HTML in a tab next to the original document |
| [Huge Files](huge-files.md) | Opens files of several GB without loading all of them |
| [Automatic Saving](autosave.md) | Keeps unsaved documents and restores them at the next start |
| [Database](database.md) | Runs the SQL that you are editing in a database client |
| [Encoding and Decoding](encode-decode.md) | Converts the selected text to URL, HTML or Base64 form |
| [One-liner](oneliner.md) | Processes the selected text with a registered line for the shell |
| [Sending to Generative AI](ai-send.md) | Sends the selected text to a generative AI command and puts the answer into the document. You register the destinations on the **Generative AI** page of **Common Settings** ([page](../common-settings/page-ai.md)) |

## Rules of this chapter

- The features here have no counterpart in SAKURA Editor. The section "Differences from SAKURA Editor" of each page says so.
- Most of the settings are in sections of `matsu.ini` that only MATSU Editor has (`[Terminal]`, `[OneLiner]`, `[AI]`, `[MATSU]`) or in a file of its own (`databases.ini`). The exception is `nHugeFileSizeMB` of huge files, which is written to `[Common]`.
- When a feature has a page in **Common Settings**, its page here says so.

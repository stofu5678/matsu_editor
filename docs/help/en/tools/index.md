<!-- ja: 9965e22f78e0d51f -->
# Commands: Tool

This chapter is about the functions in the **Tool** menu. It describes these three.

- Run External Command
- Input Completion
- Custom Menu

The other functions are described in the chapters they belong to. The table below shows where.

## Items of the Tool menu

| Item | Function | Where it is described |
|---|---|---|
| Start/Stop Recording Key Macro | `F_RECKEYMACRO` | Key macros in the chapter "Using Macros" |
| Save Key Macro | `F_SAVEKEYMACRO` | Key macros in the chapter "Using Macros" |
| Load Key Macro | `F_LOADKEYMACRO` | Key macros in the chapter "Using Macros" |
| Run Key Macro | `F_EXECKEYMACRO` | Key macros in the chapter "Using Macros" |
| Registered Macros (submenu) | List of the macros registered in the common settings | The chapter "Using Macros" |
| Run a Macro by Name... | `F_EXECEXTMACRO` | The chapter "Using Macros" |
| [Run External Command...](exec-command.md) | `F_EXECMD_DIALOG` | This chapter |
| One-liner (submenu) | List of the registered one-liners, entering and running one, settings | One-liners in the chapter "Features Only in MATSU Editor" |
| Generative AI (submenu) | List of the registered destinations (Send as it is), `F_AI_ASK`, `F_AI_LOG_SHOW`, `F_AI_SETTINGS` | [Sending to Generative AI](../matsu-only/ai-send.md#menu) in the chapter "Features Only in MATSU Editor" |
| Show Database Output | `F_ACTIVATE_SQLPLUS` | Databases in the chapter "Features Only in MATSU Editor" |
| Run on Database | `F_PLSQL_COMPILE_ON_SQLPLUS` | Databases in the chapter "Features Only in MATSU Editor" |
| Choose a Connection and Run on Database... | `F_PLSQL_COMPILE_ON_DATABASE_CHOICE` | Databases in the chapter "Features Only in MATSU Editor" |
| [Input Completion](complete.md) | `F_HOKAN` | This chapter |
| Plugin Commands | List of the commands of the enabled plugins | The chapter "Plugins and Scripting Languages" |
| [Custom Menu](custom-menu.md) (submenu) | List of the custom menus that you made | This chapter |

**One-liner**, **Generative AI** and the three database items are in the **Tool** menu of MATSU Editor. The names of the functions (those that start with `F_`) are borrowed from SAKURA Editor, but what they do is MATSU Editor's own.

## Pages of this chapter

| Page | What it does |
|---|---|
| [Run External Command](exec-command.md) | Runs a command and puts its output into the document or the Output Window. It can also pass the document to the standard input |
| [Running External Commands from a Macro (ExecCommand)](exec-command-macro.md) | Runs a command without showing the dialog. The options are passed as one number, the sum of their values |
| [Input Completion](complete.md) | Completes the word before the cursor from a list of candidates |
| [Custom Menu](custom-menu.md) | Opens your own menu of the functions you like, with a key or the mouse |

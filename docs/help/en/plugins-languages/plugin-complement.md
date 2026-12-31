<!-- ja: 7ba75f5005a297ff -->
# Input Completion

The two jacks `Complement` and `ComplementGlobal` add candidates to the input completion.

| Jack | Documents for which it is called |
|---|---|
| `ComplementGlobal` | All file types. Every plugin that declares it is called |
| `Complement` | The file types whose **File Type Settings** have chosen the plugin |

## How to use it

1. Write `ComplementGlobal=global.js` or `Complement=typed.js` in `[Plug]` of the plugin. Give `Complement` a name with `Complement.Label`.
2. These jacks are called by key operations, so only a plugin that keeps its process can use them. Write `UseCache=1` in `[Wsh]`, or `Resident=1` in `[Matsu]` ([Writing plugin.def](plugin-def.md)).
3. Enable the plugin.
4. To use `Complement`, choose the name of the plugin under **Input Completion** on the **Support** page of **File Type Settings**. `ComplementGlobal` is used without being chosen.
5. In a document, run the input completion command in the middle of a word (the default keys are `Ctrl+Space` and `Ctrl+/`).

The candidates of the plugin are added to those of the other sources (the words of the document, the lexicon file and so on).

When the plugin that you chose can no longer be used (disabled, removed, or a change was detected), the value in **File Type Settings** is kept. The list shows "(unusable plugin N)".

## When it is called

- It is called only once, when the completion command opens the list of candidates. All `ComplementGlobal` come first (in the order of the list of plugins), then the `Complement` chosen in **File Type Settings**.
- When you type after the list has opened to narrow the candidates, the plugin is not called again. The candidates already collected are narrowed by the beginning of the new word.
- MATSU Editor has no completion that opens by itself. Only the completion command calls the plugins.

## Writing the handler

Use the `Complement` object.

| Call | Description |
|---|---|
| `Complement.GetCurrentWord()` | The word before the cursor |
| `Complement.GetOption()` | The options of the completion. When the bit `1` is set, upper and lower case letters are not distinguished, in any alphabet. When the bit `2` is set, the words in the document are also a source |
| `Complement.AddList(word)` | Adds one candidate. Returns the number of candidates after adding it, or `-1` when the candidate is already in the list. An empty string is an error |

```js
// Adds two candidates that begin with the word before the caret.
var word = Complement.GetCurrentWord();
Complement.AddList(word + '_hello');
Complement.AddList(word + '_world');
```

One list can have up to 10,000 candidates. Beyond that, `AddList` returns `-1`.

## How the list appears

- The list opens with the candidates of the other sources, and the candidates of the plugins are added as they arrive.
- When the other sources have fewer than two candidates, nothing is shown until the plugins have ended. This keeps two rules: a single candidate is inserted at once, and without candidates nothing happens.
- When the document or the cursor moved while the plugin was running, the candidates that the plugin added are discarded.
- When another plugin or a macro is running in the same window, or the process of the plugin is busy with a call from another window, the plugin is skipped. The list is made from the other candidates only.

## Restrictions

The time limit is 1 second. When it is exceeded, the process is ended. Candidates added before the limit stay. It counts as a failure (3 in a row stop the plugin, see [Time Limits and Failures](plugin-limits.md)).

## Differences from SAKURA Editor

- While the completion list is open, SAKURA Editor calls the plugin again at every character typed. MATSU Editor calls it only once, when the list opens.
- Only a plugin that keeps its process can use it.
- There is a limit of 1 second.

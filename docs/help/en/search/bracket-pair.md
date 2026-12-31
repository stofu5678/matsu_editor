<!-- ja: cf20f6cdf4184e6f -->
# Matching Bracket Search

Moves to the bracket that matches the one at the cursor.

- Menu: Search → Matching Bracket Search
- Default key: `Ctrl+[`, `Ctrl+]`
- Macro: `BracketPair` (function name `F_BRACKETPAIR`)

## Behavior

- If the character at the cursor is a bracket, it is used. Otherwise the character before the cursor is used if it is a bracket. If there is no bracket, nothing happens.
- From an opening bracket, the search goes toward the end of the document, and from a closing bracket toward the beginning. Only brackets of the same kind are counted, and nesting is taken into account.
- The cursor is placed before the bracket that was found (to the left of the character).
- Brackets in strings and comments count as ordinary brackets too.
- While the selection is locked, the move extends the selection.

## Supported brackets

`( )`, `[ ]`, `{ }`, `< >`, the half-width `｢ ｣`, `【 】`, `『 』`, `「 」`, `＜ ＞`, `≪ ≫`, `《 》`, `（ ）`, `〈 〉`, `｛ ｝`, `〔 〕`, `［ ］`, `“ ”`, `〝 〟`

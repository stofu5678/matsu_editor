<!-- ja: bf5c679c2c2bfc5e -->
# Reconvert

Lets the IME convert the text at the cursor again.

## How to run it

- Menu: Edit → Reconvert
- Key: no default assignment
- Macro: none (SAKURA Editor has no macro name for this function either)
- Function name: `F_RECONVERT`

## Behavior

| OS | Behavior |
|---|---|
| Windows | Uses IMM32. The IME extends the range, the range is selected, and the IME starts the conversion. The result of the conversion replaces the selection |
| macOS, Linux | Not possible, because a program has no way to start a reconversion. The Status Bar shows the reason |

On macOS and Linux, the input method itself fetches the surrounding text when it needs it. The application therefore cannot start a conversion. SAKURA Editor does nothing when the IME does not support this. MATSU Editor shows the reason, because that is better than a menu item that silently does nothing.

On Windows, this has not yet been checked with a real IME (there is no IME in CI).

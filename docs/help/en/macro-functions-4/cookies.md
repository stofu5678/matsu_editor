<!-- ja: 3d353806215d38ce -->
# Macro Functions (4): Cookies

A table of the functions with which a macro reads the strings that an earlier macro left. The common rules are at the [start of this chapter](index.md).

- "Recorded in key macros" is "No" in all rows.
- A cookie is a pair of a name and a value (both strings). It stays after the macro that wrote it has ended, for as long as the tab is open. When you close the tab, it is gone. Cookies are only in memory and are not saved to a file.
- Each tab has its own cookies. You cannot see the cookies of another tab.

## Scope

The 1st argument of all functions is the "scope".

| Scope | Meaning |
|---|---|
| `"window"` | The scope of the window |
| `"document"` | The scope of the document |

- The two scopes are separate containers. Cookies with the same name in different scopes are different cookies.
- Both scopes belong to the tab, and last equally long.
- Write the names of the scopes in lower case. Any other string is an "unknown scope".

## Characters for names

A name can have digits (`0` to `9`), letters (`A` to `Z`, `a` to `z`), and all characters whose character code is that of `_` or greater. These include `` ` ``, `{`, `|`, `}`, `~` and characters that are not ASCII (such as Japanese). With any other character (a space, `-`, `.` and others), the name cannot be used. An empty name can be used.

The check is the same as in SAKURA Editor, so `` ` ``, `{` and others are accepted too. Macros that work in SAKURA Editor also work in MATSU Editor.

## Table

| Macro name | Arguments | Return value | Behavior | Recorded in key macros | Difference in MATSU Editor |
|---|---|---|---|---|---|
| `GetCookie` | 1 scope (string), 2 name (string) | String | Returns the value of the cookie. If there is no such cookie, or if the scope is unknown, an empty string. | No | No difference |
| `GetCookieDefault` | 1 scope (string), 2 name (string), 3 default value (string) | String | Returns the value of the cookie. If there is no such cookie, returns the default value. | No | For an unknown scope, returns an empty string and not the default value (SAKURA Editor does the same) |
| `SetCookie` | 1 scope (string), 2 name (string), 3 value (string) | Number | Writes a cookie. If it already exists, its value is replaced. The results are in the table below. | No | No difference |
| `DeleteCookie` | 1 scope (string), 2 name (string) | Number | Deletes a cookie. The results are in the table below. | No | No difference |
| `GetCookieNames` | 1 scope (string) | String | Returns the names of the cookies of the scope, joined with `,`. If there are no cookies, and also if the scope is unknown, an empty string. | No | The names are in the order of their UTF-16 units (the same as `std::map` of SAKURA Editor) |

### Results of SetCookie and DeleteCookie

| Value | Meaning | Returned by |
|---|---|---|
| 0 | It worked | `SetCookie`, `DeleteCookie` |
| 1 | Unknown scope | `SetCookie`, `DeleteCookie` |
| 2 | The name cannot be used | `SetCookie`, `DeleteCookie` |
| 5 | There is no such cookie | `DeleteCookie` |

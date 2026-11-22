# language-class: notes

Command: `printf -- '```%s\nz\n```\n' LANG | pandoc -f markdown-latex_macros -t native`.

The contract's table re-run, the same. Further, to decide *how* letters
are lowered:

| LANG | class |
|---|---|
| `ΣΑΣ` | `σασ` (`\963\945\963`: no final `ς`) |
| `İx` | `i̇x` (`i` + U+0307: the full, one-to-many mapping) |
| `ẞ` | `ß` |
| `Ǆ` | `ǆ` |
| `Ⅻ` | `ⅻ`; `Ⓐ` gives `ⓐ` |
| `objective-c++` | unchanged |

So each character is lowered alone by Unicode's full lowercase mapping,
without context (Rust's `char::to_lowercase`, not `str::to_lowercase`,
which would make the last sigma final). The two renamings apply to the
word exactly as written: `C++` stays `c++`, `Objective-C` gives
`objective-c`.

Checked against pandadown with `scripts/parse-diff` for `c++`, `C++`,
`objective-c`, `ΣΑΣ`, `İx`, `Python3`: the same.

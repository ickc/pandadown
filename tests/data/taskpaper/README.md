# TaskPaper test data

Copied as they are from [ickc/zed-taskpaper](https://github.com/ickc/zed-taskpaper)
(MIT, Kolen Cheung), commit `5bc2f6f93b303b86b19b6d855a1587192cb9bd8f`
(2026-07-28):

- `corpus/*.txt`: `tree-sitter-taskpaper/test/corpus/`, the grammar's
  tests (an input, then its tree as an S-expression). `tests/taskpaper.rs`
  prints pandadown's model in that form and compares.
- `demo.taskpaper`: `examples/demo.taskpaper`.

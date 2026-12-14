# `tests`

Unit tests live in each crate. What crosses crates goes here:

| Folder | What goes here |
|---|---|
| [`fixtures/`](fixtures/) | Signed test lists and recorded DNS queries (`*.test` domains). |
| [`e2e/`](e2e/) | Real resolver against a fake server: blocked query, allowed query and upstream down. |

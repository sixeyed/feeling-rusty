# tabwright

Text tables for the terminal. Columns line up by display width, so wide characters don't push them out of line, and a table can have rules, a frame, wrapped cells, numbers lined up on their decimal points and colour.

```rust
use tabwright::{Align, Table};

let mut table = Table::new(&[Align::Left, Align::Right]);
table.row(["tea", "2"]);
table.row(["coffee", "11"]);
table.rule();
table.row(["total", "13"]);
print!("{}", table.render());
```

```
tea      2
coffee  11
──────────
total   13
```

Licensed under MIT or Apache-2.0, at your option.

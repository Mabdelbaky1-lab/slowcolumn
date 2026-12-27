# How to help

The most useful thing is a workbook for which SlowColumn is wrong: it blames the wrong column, it calls a slow file fast, or its formula gives another result. **Do not send a file of your company.** Three ways that show nothing of it:

- the output of `slowcolumn FILE --json` (only numbers and column letters), and what you know: which column is really slow, and how you found out;
- a small invented workbook that shows the same thing;
- one formula, with a sentence about the cells that it reads.

If you read Arabic or work with an Arabic Excel: corrections of the Arabic words are welcome, also of the names of the menus. All words of the page and of the command stand in [texts.csv](../texts.csv), English and Arabic beside each other.

## Build it

You need [Rust](https://rustup.rs), Node 26 and Python 3. There is no crate and no npm package in this project, and none is added.

```sh
cargo test
cargo build --release            # the command
node tools/build.mjs             # the page, in the folder site/. It works without a server
node tools/serve.mjs             # or with one, as on GitHub
```

## Test it

```sh
python3 -I tests/more_workbooks.py samples/out                                          # once
PROGRAM=$PWD/target/release/slowcolumn EXAMPLE=samples/out/example proof/all.sh $PWD/proof/unproven.sh samples/out    # the engine: about a minute
node tests/all.mjs site                                                                 # the page, in Chrome
node tests/way.mjs site firefox                                                         # the whole way in one browser: chrome, edge, firefox, safari
```

The proofs of the engine are programs in Python that share no code with it. They make small workbooks with one known illness each, workbooks that invite a wrong answer, damaged files, and thousands of random ones. Another Chrome than the usual one: `CHROME=/path/to/chrome`. Edge, Firefox and Safari need the driver of their makers (`msedgedriver`, `geckodriver`, `safaridriver`).

## Rules

1. **Wrong advice is worse than no advice.** The tool blames no column that it cannot prove, and offers no formula whose conditions it has not looked up in the cells of the file.
2. **Which sentence is true is decided in one place**, in `crates/say`. The page and the command only show it.
3. **No sentence about Excel without a source or a measurement.** Prices stand in [prices.tsv](../crates/core/prices.tsv), each with its reason.
4. **A new formula** needs three things: its conditions in `better.rs`, cases in `proof/better.py`, and lines in the [proof workbooks](../proof-workbooks), which are then opened in the real Excel. Until these lines agree, the formula is not shown.
5. **English and Arabic are equal.** A text without its Arabic half stops the build.
6. **The page asks for nothing.** Everything that it needs stands inside it, and names out of a file are only ever text.
7. All people, companies and numbers in the examples are invented.

How the engine works: [engine.md](engine.md). What each kind of work costs: [prices.md](prices.md).

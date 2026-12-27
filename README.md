<!--
Not published yet. REPEAT marks what has to be looked at again after the test in the real Excel. The workflow does not publish as long as one mark stands here.
-->

<h1 align="center"><img src="docs/pictures/sign.svg" width="32" height="32" alt=""> SlowColumn</h1>

<p align="center"><b>See which column makes your Excel file slow, why, and what to write instead.</b></p>

<p align="center"><a href="https://mabdelbaky1-lab.github.io/slowcolumn/"><b>Open SlowColumn</b></a>. Nothing to install, nothing is uploaded.</p>

<p align="center">English · <a href="README.ar.md">العربية</a></p>

<!-- REPEAT 1: node tools/pictures.mjs again, when the prices are measured and the formulas are confirmed. Then this picture says "Your formulas make you wait", and the next one shows the new formula -->
<p align="center"><a href="https://mabdelbaky1-lab.github.io/slowcolumn/"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/pictures/answer-en-dark.png"><img src="docs/pictures/answer-en-light.png" width="820" alt="The answer for our example: On a slow computer, the formulas may make you wait. The slowest is most likely column B on the sheet Report. Below, the workbook is drawn as a sheet. Column B takes 59 percent of the width, column C 27 percent, and a column on another sheet 13 percent."></picture></a></p>

<!-- REPEAT 8: "on a phone" stays only when somebody has opened a file on one, see docs/TESTED.md -->
Drop your file on the page, or press “Try an example” there. Your browser reads the file right there in the page. It is free, and it works on Windows, on a Mac and on a phone.

## What you get

### The column, the reason, and another formula

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/pictures/change-en-dark.png"><img src="docs/pictures/change-en-light.png" width="780" alt="The first advice for the example, column B, 59 percent: Every cell goes through the whole list. Why: 640 cells hold this formula, and each reads 4 million cells. Below stands the formula, a SUMPRODUCT over whole columns, and how sure the answer is."></picture></p>

In the example, 640 rows of the sheet “Report” each go through four whole columns, all 1,048,576 rows of them. Together that is 2.7 billion cells, and nearly all of them are empty. The other formula stops at the last used row and gives the same results.

SlowColumn says "same result" only after it has looked at the cells in your file, and it lists what it looked at. When it cannot check something, it says so. When it knows no formula that is surely the same, it offers none. And a kind of formula is shown only after its test in the real Excel ([the workbooks of this test](proof-workbooks)).

### "This file is not the reason"

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/pictures/other-en-dark.png"><img src="docs/pictures/other-en-light.png" width="780" alt="This file is not the reason. All its formulas together need less than 1 second. Below, a plain picture without a wide column, and the beginning of three tests of one minute."></picture></p>

We read 49 questions of people with a slow workbook. In about 4 of 10 the reason was not in the file: the graphics card, a network drive, an add-in, an update of Office. Then SlowColumn says that, and leads you through three tests of one minute.

### And also

- **Which change made it slow?** Drop the old and the new version together. Both are drawn in the same scale.
- **What makes the file big?** Pictures, coloured empty rows, pivot data that is stored twice: how much each part takes, and what can go.
- **Which formulas read which sheet?** Look there before you delete one.
- **Something to show.** A card with shares and times but without the names and the content of your file (its shape, such as column letters and the number of sheets, can be seen), one page for your manager, and a question for your IT team.
- **Two languages.** Arabic and English, with your sheet drawn from right to left when it is one.

## Your file stays on your computer

You do not have to believe us:

1. **Go offline.** Open the page, switch off your internet, and then open your file.
2. **Watch the network.** Press <kbd>F12</kbd>, choose Network, and open your file. No request to any website appears.
3. **Read the rule.** The page forbids itself every connection with `connect-src 'none'`, and your browser enforces it. There are no trackers, no cookies, and no parts from other sites.

All promises, and what is not promised: [docs/PRIVACY.md](docs/PRIVACY.md).

## How sure is it?

- **The work is counted.** SlowColumn reads every formula and counts the cells it has to read. Where a search can stop early, it knows the least and the most.
  <!-- REPEAT 2: when the prices are measured: "**The time is calculated.** We measured in Excel, on one computer, how long each function needs for one cell. The [table](docs/prices.md) is public. A slower computer needs longer, often several times as long, so trust the shares more than the seconds." -->
- **The time is an estimate.** It comes from measurements that others have published, and yours may be very different. The [table](docs/prices.md) is public. Trust the shares more than the seconds. Press <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>F9</kbd> in Excel, type how many seconds it needs, and all times fit your computer.
- **Every answer says how sure it is**: sure, fairly sure, or not sure, with the reason. A column that cannot be proven is not blamed.

It cannot see your computer, your add-ins, macros, or data that comes from other files. It reads `.xlsx` and `.xlsm`, not the older `.xls`, not `.xlsb`, and no file with a password.

Do not take our word for it. Your own Excel can check both promises:

<!-- REPEAT 5: only when both workbooks were opened in the real Excel and agree -->

- **Same result?** Open [same-result.xlsx](proof-workbooks/same-result.xlsx). It holds 88 pairs of a slow and a faster formula, and cell B1 of the sheet Answers counts the pairs in which your Excel does not agree with us.
- **Faster?** Load a slow practice file and its repaired copy from the [practice page](https://mabdelbaky1-lab.github.io/slowcolumn/practice/), press <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>F9</kbd> in both, and use a stopwatch.

## This page, or an add-in?

| Take an add-in such as [FastExcel](https://fastexcel.wordpress.com/) or [MART](https://martforexcel.com/speed-up-excel-workbook) when | Take SlowColumn when |
|---|---|
| you may install it, and you want real seconds, measured inside your own Excel for Windows | you may not install anything, or you have a Mac |
| you tune formulas every day | you want to know **which column**, and whether another formula gives the **same result with the cells of your file** |
| | the reason may not be in the file at all |
| | you want to read the answer in Arabic, or show it to somebody without showing the file |

Both together work well: find the column here, and measure it there.

## In the command line

<!-- REPEAT 3: after the test in Excel again. tests/readme.py says whether it still agrees with the program -->

```console
$ slowcolumn example.xlsx

On a slow computer, the formulas may make you wait. The slowest is most likely
column B on the sheet “Report”.
Calculating the whole file takes up to 8 minutes.

  Report!B         ███████████████▍            59%  up to 5 minutes
  Report!C         ███████▏                    27%  up to 2 minutes
  Items!B          ███▌                        13%  up to 1 minute
  the rest         ▎                            1%

1. Every cell goes through the whole list
   Report!B2:B641, Paid this quarter, about 59%, up to 5 minutes
   640 cells hold this formula, and each reads 4 million cells.
   ...
```

Does a program or a script make your workbooks? Stop a slow one before it is sent:

```console
$ slowcolumn check example.xlsx --max-cells 1000000

example.xlsx is over the limit: its formulas read 10 million cells.
Allowed: 1 million cells.
On a slow computer, the formulas may make you wait. The slowest is most likely
column B on the sheet “Report”.
```

It ends with 0 when the file is within the limit, with 1 when it is over it, and with 2 when it could not be read. `--json` gives the whole answer to other programs, without names and formulas unless you ask for them.

Download it for Windows, macOS or Linux from the [releases](https://github.com/Mabdelbaky1-lab/slowcolumn/releases/latest), or build it with `cargo install --path crates/cli`. The program for Windows is not signed, so Windows may ask before it starts it.

## Learn with it

[Twelve practice files](https://mabdelbaky1-lab.github.io/slowcolumn/practice), each slow, large or healthy for another reason. Guess first, then drop the file on the page. All people, companies and numbers in them are invented.

## Build it yourself

You need [Rust](https://rustup.rs), Node 26 and Python 3. No package is loaded, only the parts of Rust for the web.

```sh
git clone https://github.com/Mabdelbaky1-lab/slowcolumn
cd slowcolumn
cargo test
node tools/build.mjs   # makes the folder "site", which works without a server
```

The page on the internet is made from this code, and you can check it: take the version that stands at the end of the page, build it, and compare its `site/SHA256SUMS` with [the one of the page](https://mabdelbaky1-lab.github.io/slowcolumn/SHA256SUMS). Every change is built twice, in two folders, and both builds must have the same bytes. GitHub hosts the page and so sees that somebody opened it, as every host does. It never sees your file.

The engine is written in Rust and is the same in the page and in the command line. How it works: [docs/engine.md](docs/engine.md). How you can help: [docs/CONTRIBUTING.md](docs/CONTRIBUTING.md). In which browsers it was tested: [docs/TESTED.md](docs/TESTED.md).

## Licence

[MIT](LICENSE). AI tools helped in the process.

Not connected with Microsoft. Excel is a trademark of Microsoft.

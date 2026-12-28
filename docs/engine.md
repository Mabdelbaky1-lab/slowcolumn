# The engine

It reads a workbook piece by piece, counts the work of every column of formulas, and says which column makes people wait, why, how sure that is, and for some kinds of formulas what to write instead. The page and the command line use the same engine and give the same answer, letter for letter.

It is written in Rust without a foreign package. The core has no `unsafe` code and is built without the standard library, so it has no way to open a file or a connection: it asks for bytes, and it gives back text.

**One rule stands above all others: wrong advice is worse than no advice.** The engine never blames a column that it cannot prove.

## Where things are

| Place | Job |
|---|---|
| `crates/core/src/source.rs` | the window on the bytes, and all reasons to stop, as fixed words |
| `zip.rs`, `inflate.rs`, `crc.rs` | the container and the unpacking, with limits |
| `xml.rs`, `sheet.rs`, `book.rs` | the cells, and everything around the cells |
| `formula.rs`, `groups.rs` | the words of a formula, the parser, and each different formula once |
| `rules.rs` | which colour rules are copies, and which cells the copies cover together |
| `count.rs`, `rows.rs` | how many cells an area holds, for a whole column of formulas at once |
| `table.rs` with `functions.tsv`, `prices.tsv`, `offers.tsv` | what each function does, what each kind of work costs, and which better formulas the real Excel has confirmed |
| `plan.rs` | the work of one formula as a list of pieces, each with a price, an area and a reason |
| `recalc.rs` | the order of calculation, circles, and what one change starts |
| `look.rs` | the second look: the values behind the slowest formulas, only for yes-or-no conditions |
| `better.rs` | what to write instead |
| `answer.rs` | the verdicts |
| `report.rs`, `report.schema.json` | the one JSON format |
| `crates/say` | which sentence is true for an answer |
| `crates/cli`, `crates/web` | the command, and the module for the page: five functions out, two in |
| `proof` | programs in Python that attack the engine. They share no code with it |

## The rules

### Reading

| Rule | Reason |
|---|---|
| R1. The file is read in pieces. No part of it ever stands in memory as a whole. | files of hundreds of megabytes on a small computer |
| R2. Every size, checksum and address is checked. What does not fit stops the reading with a fixed word. | half a file gives a wrong blame |
| R3. There are limits: 100,000 parts, 10,000 sheets, 32 GB of text, 32 MB for one element, 65,536 signs for a formula. | files that are made to unpack without end |
| R4. Shared formulas are understood also when the copy stands before its text. An array formula counts once, and a spilled area belongs to its first cell. | Excel itself writes them this way |
| R5. Also read: the strict format, prefixes in the XML, texts inside the cells, files from LibreOffice, Google Sheets and libraries. | real files |
| R6. A password, `.xls`, `.xlsb`, a file that is cut off and another kind of document each have a word of their own. | the page can say what to do |
| R7. Two parts with the same name are refused. | programs disagree which one counts |

### Counting

| Rule | Reason |
|---|---|
| C1. The parser never guesses. An unknown sign or order refuses the formula, and its column is then "unknown". | wrong advice is worse than none |
| C2. Every number that depends on a price is a pair, least and most. The middle is used only for sorting, drawing and showing. Where the borders hold a way of working that nobody has measured, it is the middle of the measured way. | nobody knows the exact price on your computer |
| C3. Areas end at the last used row, except inside work with arrays (`SUMPRODUCT`, array formulas), where empty rows cost time too. | [whole columns do no harm in SUMIFS, but they do in SUMPRODUCT](https://fastexcel.wordpress.com/2015/12/12/excel-full-column-references-and-used-range-good-idea-or-bad-idea/) |
| C4. Repeated searches and equal conditions use an index only when the list stands still and the version of Excel is known to have one. Not known: both cases stand between the borders. | [Microsoft: performance and limit improvements](https://learn.microsoft.com/en-us/office/vba/excel/concepts/excel-performance/excel-performance-and-limit-improvements) |
| C5. A branch of `IF` costs at least nothing. | it may never be taken |
| C6. A circle costs between one round and all rounds that the file allows. It is reported only when every step of it is sure. | the number of rounds stands in no file |
| C7. A function that is not known has no upper price, and it may ask to be calculated always. | macros and add-ins |
| C8. The version number of the file is translated: minus 10,000 for new files from Windows, "old" for a small `lastEdited`, "not known" for the Mac, whose number is a date. A person can choose "Excel 365 on a Mac", the program of the measurement. | each program writes another number |
| C9. A search word that can hold `*` or `?` gets the price of a pattern without an index as its upper border. The engine knows it from the formula and from the cells. | no page says whether an index helps there |
| C10. Inside a colour rule no index is counted on, and all of it is work for one core. | nobody has seen an index there |
| C11. A column that meets a row makes a table: `A1:A3000=TRANSPOSE(A1:A3000)` is nine million comparisons, not 3,000. The same holds for `MMULT`. | one cell can do more than a whole column beside it |
| C12. Texts that a formula has made, inside the list of a condition such as `COUNTIF`, get the price of a pattern as their upper border too. | in the real Excel one such list needed nine times as long as typed texts, and nobody knows yet why |
| C13. The prices were measured in Excel for the Mac, which has an index for exact searches and none for conditions. For Windows, where Microsoft names an index for conditions, the measured price is only the dear end. The time that is shown is the measured one, for every version of Excel. | nobody has measured Excel for Windows yet |

### After every change

| Rule | Reason |
|---|---|
| A1. What a change starts is followed cell by cell up to 4 million formulas. Above that it is followed column by column, and then everything is only "perhaps". | time and memory |
| A2. `starts` names up to eight columns that start the work, and every column says on which of them it hangs. | otherwise a harmless `TODAY` gets the blame for the `OFFSET` beside it |
| A3. A function that is always calculated counts also in a branch that is never taken. | [Volatile functions](https://www.decisionmodels.com/calcsecretsi.htm) |
| A4. When the calculation is set to "by hand", nothing happens after a change, and the answer says so. | a true sentence in the usual state would be false here |
| A5. A formula that was not understood may hold `NOW()` or `OFFSET`. It counts under `formulas_perhaps`. | "nothing is repeated" would be a guess |

### Blaming

| Rule | Reason |
|---|---|
| B1. **Sure**: the column is above all others for every mixture of prices between the borders, and it does at least 30 percent of the work. | the guard against a wrong blame |
| B2. **Fairly sure**: it is the worst with cheap prices, with dear prices, and in the way that was measured, each time at least 1.5 times ahead and with at least 30 percent. | close pairs are named together |
| B3. Beside a column of unknown time another one is named only when it alone surely needs a second. | "it is one of these" would be a promise that the unknown one can break |
| B4. "The formulas are not the reason" is said only when the dear case on the slowest computer stays below 1 second, after a change below 0.3 seconds. "This file is not the reason" needs more: nothing in it that can open slowly, such as the old way of sharing, a protected structure, macros, queries, or thousands of links, lists, comments or formats. | the middle never decides, and a fast formula clears only the formulas |
| B5. `but` lists what could be just as bad: unknown columns, circles, colour rules. With one entry the answer is at most "fairly sure". | a sentence that names a reason has to name its doubt |
| B6. When the work is spread, `spread_over` adds up the same kind of work on all sheets. | forty sheets with the same running total have one cause |
| B7. One place decides which columns a sentence names: `Answer::named`. | page, command and JSON cannot differ |
| B8. Verdicts compare waiting times, not work. Every column has a least and a most number of cores that can help it. A verdict has to hold with two cores and with many. | [Multithreaded recalculation](https://learn.microsoft.com/en-us/office/client-developer/excel/multithreaded-recalculation-in-excel): a chain, `INDIRECT` or one single large formula uses one core |
| B9. `hardly`: less than a fifth of what people feel on the computer of the measurement, and the dear case below six times that border. Then no column is named. Never with estimated prices. | nobody is blamed for a fiftieth of a second |

### What to write instead

| Kind | From | To |
|---|---|---|
| `running_total` | `=SUM($F$2:F2)` | `=SUM(OFFSET(G2,-1,0),F2)` |
| `running_total_simple` | the same | `=SUM(G1,F2)`, when the first form would be repeated after every change |
| `conditional_sum` | `=SUMPRODUCT((A=x)*(B>y)*F)` | `=SUMIFS(F,A,x,B,">"&y)` |
| `conditional_count` | the same without amounts | `=COUNTIFS(...)` |
| `asked_twice_na`, `asked_twice_error` | `=IF(ISNA(x),y,x)`, with `ISERROR` | `=IFNA(x,y)`, `=IFERROR(x,y)` |

A formula leaves the engine only when three things are true:

1. every condition of its kind (K1 to K21 in `better.rs` and `answer.rs`) was looked up in the cells and holds. One that is broken or not known is named, with the first cell that breaks it;
2. the real Excel has confirmed this kind with the proof workbooks (`offers.tsv`). The module inside the page has no way to ask for an unconfirmed one;
3. the person asked for formulas.

The text of the old formula is used again letter for letter. Only the frame around it is new.

## Privacy

Only `report.rs` writes text, in three steps. `bare` is the normal case and holds no word of the file: numbers, column letters and names of built-in functions. `names` adds names of sheets, headings and names of unknown functions. `formulas` adds one formula for each column and the different colour rules.

`bare` still shows the shape of a file: the number of sheets, rows and formulas, their sizes, and when it was saved. Somebody who knows the file can recognise it.

`proof/check_report.py` puts a marked word into more than 30 places of a workbook (names, links, rules, comments, connections, the author) and looks for all of them in every kind of answer, also after damaging the file in 300 places.

## The format

`sheet-cost-report/1`, described by [`report.schema.json`](../crates/core/report.schema.json). Every answer in the proofs is checked against it. `null` as `most` means: nobody can know it from the file. `1!C` is column C of the first sheet, hidden sheets counted.

| `code` | Columns | What may be said |
|---|---|---|
| `one_column` | exactly one | "it is column C" |
| `columns_together` | one block, or several columns with the same search | "columns C to G together" |
| `one_of_these` | the candidates | "one of these", never which one |
| `spread` | the candidates, can be empty | "no single column" |
| `not_the_formulas` | none | "the formulas are not the reason", but first look at `findings` and at links |
| `not_known` | those with unknown time | "we cannot tell the time of these columns" |
| `what_if_table`, `no_formulas` | none | see `beside` and `findings` |
| `nothing`, `only_when_asked` | none | only after a change |
| `perhaps_the_colour_rules` | none | only after a change, "perhaps" |

`felt` says whether people notice it: `yes`, `perhaps`, `hardly`, `no`. Each time has three numbers. `least` and `most` hold for every computer that people may have, and only they decide about blame. `about` is the time on the computer of the measurement, and it is only for showing.

For two versions of one file: `file.saved` is the time of the last saving, or null. `formula.key` is the same for every copy of a formula, on every sheet and in every file.

## Prices

All in one file, [`prices.tsv`](../crates/core/prices.tsv), and as a page for people: [prices.md](prices.md). `prices.state` says how much of the work of this one file rests on measured prices; `prices.list` says it about the whole table. `tools/take_prices.py` takes a measurement over, and refuses it when the engine does not name the columns that Excel itself needs the most time for. The two ends of a measured price are as far apart as a column of a real workbook was from the list: 1.75 times. The proof `against_excel.py` asks the engine about the six workbooks of the trial. It needs the folder of the trial, so it runs only on the computer of the measurement.

## Time and memory

Apple M5 with 10 cores, 28 December 2026, a workbook with 361,080 formulas (35 MB unpacked): the command needs 0.2 seconds and 13 MB, the web module in Node 0.4 seconds and 10 MB.

## The proofs

```sh
cargo build --release
python3 samples/make_samples.py samples/out && python3 samples/make_example.py samples/out/example
python3 tests/more_workbooks.py samples/out
EXAMPLE=samples/out/example proof/all.sh "$PWD/proof/unproven.sh" samples/out     # the command
EXAMPLE=samples/out/example proof/all.sh "$PWD/proof/module.sh" samples/out       # the web module, after: node tools/build.mjs --proofs
```

| Proof | What it does |
|---|---|
| `check_illnesses.py` | 67 small workbooks with one illness each. The numbers were worked out by hand, or come from examples of Microsoft |
| `blame.py` | 38 workbooks that invite a wrong blame |
| `stranger.py` | twelve workbooks of somebody who has not built the tool, with the honest answer written down before |
| `samples_truth.py` | the twelve practice files, in both languages, against their written truth |
| `better.py` | random workbooks with nasty values: does the new formula give the same result? In four worlds, because region and spelling change what Excel does |
| `after_advice.py` | follows each advice and asks again. Our own advice may never make a file worse |
| `copies.py`, `details.py` | copied colour rules, dead names, the time of saving, the number of a formula |
| `gate.py` | nothing is shown that the real Excel has not confirmed, neither by the command nor by the module of the page |
| `check_report.py` | the form of the answer, its borders, and privacy |
| `slow.py` | random workbooks against a second, slow counter that lists every cell |
| `damage.py` | hostile and damaged files |
| `many_different.py`, `large_chain.py` | a million different formulas, more than 4 million formulas |
| `same_answer.py` | the command and the module, letter for letter |
| `against_excel.py` | does the first sentence name the column that the real Excel needed the most time for? Six workbooks, one Mac |

A change of the engine begins with a workbook that shows the fault. Add it to `illnesses.py` or `blame.py`, see it fail, and then repair the engine.

## What nobody has proven

1. What `prices.md` marks as an estimate was not measured. The rest was measured once, on one Mac. Excel for Windows was not measured at all.
2. "The same result" was checked against a model of Microsoft's written rules, and the proof workbooks asked the real Excel: all 69 lines with an expectation agree in Excel 16.118 for the Mac, after the model was repaired for three of them. In Excel for Windows nobody has opened them yet. A new kind of formula is not shown before its lines agree.
3. How Excel deals out the work to the cores is not public. The number of useful cores is a border that comes from the order of calculation.
4. How often Excel makes an index again, and how many rounds a circle needs: only borders.
5. Text functions on very long texts can need more time than their upper price.
6. A second circle in one group of cells can be missed when the first way into it goes through a branch of `IF`. The answer then says less, not something false.
7. Dates and amounts that are written as text are known for 13 languages, for all currencies of ISO 4217 and for all signs of money in Unicode. In another language such a text is refused only when numbers stand in the same list or among the keys.
8. Exact searches in a list of texts that formulas have made: the price of typed texts stands there, and nobody has compared.
9. No published number exists for the time of colour rules, drop-down lists, comments and drawings, so the engine gives none.

# What one piece of work costs

<!-- Made by tools/take_prices.py --page from crates/core/prices.tsv. Do not change it by hand. -->

SlowColumn counts the work in your file: how many cells every formula reads. To turn this work into time it needs a price for each kind of work. This page shows all of them.

**These prices are estimates. None of them was measured in the real Excel yet.** They come from pages of 2007 to 2015 and from our own judgement, and the two ends of each price are far apart on purpose. That is why the tool often says "one of these columns" and not "this column".

## How to read the table

- All prices are nanoseconds on **one** core. A nanosecond is a billionth of a second: 60,000 formulas that read 30,000 cells each, at 1 nanosecond for a cell, need 1.8 seconds.
- Every price has two ends. The true one should lie between them. Only a column that is the slowest for every mixture of prices between these ends is called "sure".
- "Each empty cell" counts only cells between filled ones. Whole columns such as `A:A` end at the last used row.
- "Each row of an index" is paid once for a whole column of formulas, not for each formula.
- "No limit": nobody can know it from the file.

| Work | each call | each cell | each empty cell | each row of an index | basis |
|---|---|---|---|---|---|
| every formula | 100 to 2,000 | 0 | 0 | 0 | published |
| a value out of another cell | 0 to 100 | 0 | 0 | 0 | own estimate |
| one + - * / & or comparison | 5 to 200 | 0 | 0 | 0 | own estimate |
| any other small function | 10 to 4,000 | 0 | 0 | 0 | own estimate |
| any other text function | 50 to 12,000 | 0 to 50 | 0 | 0 | own estimate |
| any other function that reads an area | 20 to 500 | 7 to 45 | 0 to 0.3 | 0 | published |
| `SUM` | 20 to 500 | 14.8 | 0 to 0.3 | 0 | published |
| `SUBTOTAL` | 20 to 1,000 | 14.8 to 60 | 0 to 20 | 0 | own estimate |
| `AGGREGATE` | 20 to 1,000 | 14.8 to 60 | 0 to 20 | 0 | own estimate |
| any other condition | 50 to 1,500 | 15 to 100 | 0 to 0.3 | 0 | published |
| a condition with * or ? | 50 to 1,500 | 15 to 500 | 0 to 0.3 | 0 | own estimate |
| any other exact search | 50 to 1,000 | 10 to 55 | 0 to 0.3 | 0 | published |
| a condition, when an index is there | 50 to 10,000 | 0 to 100 | 0 to 0.3 | 20 to 1,000 | published |
| an exact search, when an index is there | 50 to 5,000 | 0 to 55 | 0 to 0.3 | 20 to 1,000 | published |
| one halving in a sorted list | 10 to 300 | 0 | 0 | 0 | own estimate |
| any other work with arrays | 20 to 500 | 5 to 100 | 1 to 40 | 0 | published |
| sorting, for each halving | 100 to 2,000 | 5 to 100 | 0 to 0.3 | 0 | own estimate |
| trial and error, such as IRR | 500 to 100,000 | 50 to 5,000 | 0 to 0.3 | 0 | own estimate |
| asking a pivot table | 200 to no limit | 0 | 0 | 0 | own estimate |
| waiting for another program or the internet | 1,000 to no limit | 0 to no limit | 0 | 0 | own estimate |
| a function that is not known, such as a macro | 100 to no limit | 0 to no limit | 0 to no limit | 0 | own estimate |
| a cell in another workbook | 50 to 100,000 | 10 to 5,000 | 0 to 1 | 0 | own estimate |

## Other numbers

- Other computers: 0.05 to 3 times as long as the computer of 2015 to which the prices belong (own estimate).
- All cores together: 1 to 64 times as fast as one core (own estimate).
- Excel for Windows keeps an index for exact searches from build 10827 on, and for conditions from build 12827 on ([Microsoft](https://learn.microsoft.com/en-us/office/vba/excel/concepts/excel-performance/excel-performance-and-limit-improvements)).
- A wait is felt from 100 ms on, and always above 1,000 ms. After a single change: from 100 ms on, always above 300 ms.

## Where the estimates come from

- [Full column references and the used range](https://fastexcel.wordpress.com/2015/12/12/excel-full-column-references-and-used-range-good-idea-or-bad-idea/), FastExcel, 2015
- [Improving calculation performance](https://learn.microsoft.com/en-us/office/vba/excel/concepts/excel-performance/excel-improving-calculation-performance), Microsoft
- [Performance and limit improvements](https://learn.microsoft.com/en-us/office/vba/excel/concepts/excel-performance/excel-performance-and-limit-improvements), Microsoft

The reason for each line stands in [`crates/core/prices.tsv`](../crates/core/prices.tsv). The command line takes another list with `--prices FILE`.

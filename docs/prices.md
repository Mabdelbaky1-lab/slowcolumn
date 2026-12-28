# What one piece of work costs

<!-- Made by tools/take_prices.py --page from crates/core/prices.tsv. Do not change it by hand. -->

SlowColumn counts the work in your file: how many cells every formula reads. To turn this work into time it needs a price for each kind of work. This page shows all of them.

Measured in Excel 16.118.1 (1219) on 2026-12-28, on a Mac with M5. **One computer, one version of Excel. Nobody has measured Excel for Windows yet.** A line that is not marked as measured is an estimate, converted to the same computer, with borders far apart.

## What the test in Excel said

Before the test we wrote down which columns of six invented workbooks Excel would need the most time for. Then Excel calculated them, and we compared.

| | The slowest columns were right |
|---|---|
| Our first guess, with prices from old pages | in 1 of 6 workbooks |
| The same calculation with the measured prices | in 5 of 6 |
| Only counting cells, without any price | in 2 of 6 |

**Our first guess was wrong, and the measurement repaired it.** So this list holds the measured prices. Then we asked SlowColumn itself about the same six workbooks: its first sentence held the slowest column each time, alone in two workbooks and as "one of these" in four, and it called no slow column harmless.

What was wrong or is still open:

- **In one workbook the measured prices still put another column first.** Excel needed the most time for `COUNTIF` over 20,000 texts such as "Dept 07|A1003", which a formula had put together. For each cell that was nine times as long, on one core, as for the short typed texts of our price test. We do not know yet whether the formula, the length or the equal beginnings make the difference. Until somebody has measured it, such a list has a wide upper border, and SlowColumn says "one of these columns" instead of naming one.
- **A real workbook is not a price test.** The same work needed up to 1.7 times as long, or only three quarters as long, as the list says. So the two ends of every measured price are 1.75 times below and above it.
- **Exact searches** (`VLOOKUP`, `MATCH`, `XLOOKUP`) needed the same time for 2,000 and for 8,000 formulas: this Excel makes an index once and then asks it. **Conditions** (`SUMIFS`, `COUNTIF`) had no index: every cell was read each time. Microsoft says that Excel for Windows has one there too, so for Windows both cases stand between the borders, and no such column is called "sure" there. The time and the share that are shown are the measured ones. In [an example of Microsoft](https://learn.microsoft.com/en-us/office/vba/excel/concepts/excel-performance/excel-performance-and-limit-improvements) 1,200 such formulas over a million cells needed 20 seconds before and 8 seconds with the index: quicker, but not nothing.
- **The six workbooks set the width of the borders**, so they are no longer an independent test of them. The next test is one on Windows.

Other computers and other versions need another time. In our calculation they need 0.8 to 8 times as long as this one, which is an estimate.

## How to read the table

- All prices are nanoseconds on **one** core. A nanosecond is a billionth of a second: 60,000 formulas that read 30,000 cells each, at 1 nanosecond for a cell, need 1.8 seconds.
- Every price has two ends. The true one should lie between them. Only a column that is the slowest for every mixture of prices between these ends is called "sure".
- "Each empty cell" counts only cells between filled ones. Whole columns such as `A:A` end at the last used row.
- "Each row of an index" is paid once for a whole column of formulas, not for each formula.
- "No limit": nobody can know it from the file.

| Work | each call | each cell | each empty cell | each row of an index | basis |
|---|---|---|---|---|---|
| every formula | 1 to 167 | 0 | 0 to 0.0493 | 0 | **measured** |
| a value out of another cell | 0 to 16.4 | 0 | 0 | 0 | own estimate |
| one + - * / & or comparison | 1 to 167 | 0 | 0 to 0.0493 | 0 | **measured** |
| any other small function | 0.411 to 658 | 0 | 0 | 0 | own estimate |
| any other text function | 2.06 to 1,974 | 0 to 8.22 | 0 | 0 | own estimate |
| any other function that reads an area | 0.823 to 82.2 | 0.288 to 7.4 | 0 to 0.0493 | 0 | published |
| `SUM` | 12.4 to 37.9 | 0.696 to 2.13 | 0 to 0.0493 | 0 | **measured** |
| `SUBTOTAL` | 51.3 to 157 | 1.49 to 4.58 | 0 to 0.0493 | 0 | **measured** |
| `AGGREGATE` | 51.3 to 157 | 1.49 to 4.58 | 0 to 0.0493 | 0 | `SUBTOTAL`, which was measured |
| any other condition | 2.06 to 247 | 0.617 to 16.4 | 0 to 0.0493 | 0 | published |
| a condition with * or ? | 2.06 to 247 | 0.617 to 82.2 | 0 to 0.0493 | 0 | own estimate |
| any other exact search | 2.06 to 164 | 0.411 to 9.05 | 0 to 0.0493 | 0 | published |
| a condition, when an index is there | 2.06 to 1,645 | 0 to 16.4 | 0 to 0.0493 | 0.823 to 1,591 | published |
| an exact search, when an index is there | 2.06 to 1,355 | 0 to 9.05 | 0 to 0.0493 | 0.823 to 1,591 | published |
| one halving in a sorted list | 0.411 to 49.4 | 0 | 0 | 0 | own estimate |
| any other work with arrays | 0.823 to 82.2 | 0.206 to 16.4 | 0.0411 to 6.58 | 0 | published |
| sorting, for each halving | 4.11 to 329 | 0.206 to 16.4 | 0 to 0.0493 | 0 | own estimate |
| trial and error, such as IRR | 20.6 to 16,450 | 2.06 to 822 | 0 to 0.0493 | 0 | own estimate |
| asking a pivot table | 8.22 to no limit | 0 | 0 | 0 | own estimate |
| waiting for another program or the internet | 41.1 to no limit | 0 to no limit | 0 | 0 | own estimate |
| a function that is not known, such as a macro | 4.11 to no limit | 0 to no limit | 0 to no limit | 0 | own estimate |
| a cell in another workbook | 2.06 to 16,450 | 0.411 to 822 | 0 to 0.165 | 0 | own estimate |
| `ABS` | 1 to 167 | 0 | 0 to 0.0493 | 0 | **measured** |
| `AND` | 4.1 to 167 | 0 | 0 to 0.0493 | 0 | **measured** |
| `AVERAGE` | 42.1 to 129 | 1.44 to 4.42 | 0 to 0.0493 | 0 | **measured** |
| `AVERAGEIF`, an equal value | 0 | 1.36 to 4.15 | 0 to 0.0493 | 0 | **measured** |
| `AVERAGEIFS`, an equal value | 0 | 0.889 to 2.72 | 0 to 0.0493 | 0 | `SUMIFS`, an equal value, which was measured |
| `CHOOSE` | 0 | 0 | 0 to 0.0493 | 0 | **measured** |
| `COLUMN` | 1 to 167 | 0 | 0 to 0.0493 | 0 | `ROW`, which was measured |
| `CONCAT` | 28.5 to 87.4 | 0 | 0 to 0.0493 | 0 | `TEXTJOIN`, which was measured |
| `CONCATENATE` | 28.5 to 87.4 | 0 | 0 to 0.0493 | 0 | `TEXTJOIN`, which was measured |
| `COUNT` | 0 | 0.33 to 1.01 | 0 to 0.0493 | 0 | **measured** |
| `COUNTA` | 0 | 0.472 to 1.44 | 0 to 0.0493 | 0 | **measured** |
| `COUNTIF`, a pattern with * or ? | 57.5 to 176 | 26.8 to 82 | 0 to 0.0493 | 0 | **measured** |
| `COUNTIF`, an equal value | 0 | 1.35 to 4.13 | 0 to 0.0493 | 0 | **measured** |
| `COUNTIF`, an equal number | 0 | 1.34 to 4.09 | 0 to 0.0493 | 0 | **measured** |
| `COUNTIF`, larger, smaller or not equal | 15.1 to 46.1 | 1.71 to 5.24 | 0 to 0.0493 | 0 | **measured** |
| `COUNTIF`, the area grows from row to row | 5.89 to 18 | 5.86 to 17.9 | 0 to 0.0493 | 0 | **measured** |
| `COUNTIFS`, an equal value | 178 to 544 | 1.06 to 3.23 | 0 to 0.0493 | 0 | **measured** |
| `COUNTIFS`, larger, smaller or not equal | 0 | 0.993 to 3.04 | 0 to 0.0493 | 0 | **measured** |
| `DATE` | 3.38 to 10.3 | 0 | 0 to 0.0493 | 0 | `MONTH`, which was measured |
| `DAY` | 3.38 to 10.3 | 0 | 0 to 0.0493 | 0 | `MONTH`, which was measured |
| `EDATE` | 3.38 to 10.3 | 0 | 0 to 0.0493 | 0 | `MONTH`, which was measured |
| `EOMONTH` | 3.38 to 10.3 | 0 | 0 to 0.0493 | 0 | `MONTH`, which was measured |
| `FIND` | 23.4 to 71.5 | 0 | 0 to 0.0493 | 0 | `SEARCH`, which was measured |
| `FREQUENCY` | 51.8 to 159 | 2.81 to 8.62 | 0 to 0.0493 | 0 | **measured** |
| `IF` | 1 to 167 | 0 | 0 to 0.0493 | 0 | **measured** |
| `IFERROR` | 26.6 to 81.4 | 0 | 0 to 0.0493 | 0 | **measured** |
| `IFNA` | 26.6 to 81.4 | 0 | 0 to 0.0493 | 0 | `IFERROR`, which was measured |
| `INDEX` | 97.5 to 299 | 0 | 0 to 0.0493 | 0 | **measured** |
| `INDIRECT` | 618 to 1,892 | 0 | 0 to 0.0493 | 0 | **measured** |
| `INT` | 1 to 167 | 0 | 0 to 0.0493 | 0 | `ABS`, which was measured |
| `ISBLANK` | 3.61 to 167 | 0 | 0 to 0.0493 | 0 | `ISNUMBER`, which was measured |
| `ISERROR` | 3.61 to 167 | 0 | 0 to 0.0493 | 0 | `ISNUMBER`, which was measured |
| `ISNA` | 3.61 to 167 | 0 | 0 to 0.0493 | 0 | `ISNUMBER`, which was measured |
| `ISNUMBER` | 2.1 to 167 | 0 | 0 to 0.0493 | 0 | **measured** |
| `ISTEXT` | 3.61 to 167 | 0 | 0 to 0.0493 | 0 | `ISNUMBER`, which was measured |
| `LARGE` | 22.4 to 68.6 | 21.3 to 65.4 | 0 to 0.0493 | 0 | **measured** |
| `LEFT` | 32.3 to 98.8 | 0 | 0 to 0.0493 | 0 | **measured** |
| `LEN` | 32.3 to 98.8 | 0 | 0 to 0.0493 | 0 | `LEFT`, which was measured |
| `LOOKUP` | 22.7 to 69.4 | 8.66 to 26.5 | 0 to 0.0493 | 0 | **measured** |
| `LOWER` | 1 to 167 | 0 | 0 to 0.0493 | 0 | `TRIM`, which was measured |
| `MATCH`, a pattern with * or ? | 57.3 to 175 | 12.3 to 37.6 | 0 to 0.0493 | 0 | **measured** |
| `MATCH`, array | 23 to 70.5 | 18.6 to 56.9 | 0 to 0.0493 | 0 | **measured** |
| `MATCH`, exact search | 442 to 1,355 | 0 | 0 to 0.0493 | 513 to 1,571 | **measured** |
| `MATCH`, exact search among numbers | 319 to 976 | 0 | 0 to 0.0493 | 349 to 1,067 | **measured** |
| `MAX` | 25.7 to 78.8 | 0.843 to 2.58 | 0 to 0.0493 | 0 | **measured** |
| `MAXIFS`, an equal value | 289 to 886 | 1.37 to 4.19 | 0 to 0.0493 | 0 | **measured** |
| `MEDIAN` | 21.8 to 66.8 | 31.6 to 96.7 | 0 to 0.0493 | 0 | **measured** |
| `MID` | 1 to 167 | 0 | 0 to 0.0493 | 0 | **measured** |
| `MIN` | 25.7 to 78.8 | 0.843 to 2.58 | 0 to 0.0493 | 0 | `MAX`, which was measured |
| `MINIFS`, an equal value | 289 to 886 | 1.37 to 4.19 | 0 to 0.0493 | 0 | `MAXIFS`, an equal value, which was measured |
| `MOD` | 38.3 to 117 | 0 | 0 to 0.0493 | 0 | **measured** |
| `MONTH` | 3 to 11.6 | 0 | 0 to 0.0493 | 0 | **measured** |
| `NETWORKDAYS` | 27.9 to 85.3 | 0 | 0 to 0.0493 | 0 | **measured** |
| `NOT` | 7.03 to 167 | 0 | 0 to 0.0493 | 0 | `AND`, which was measured |
| `NOW` | 421 to 1,288 | 0 | 0 to 0.0493 | 0 | `TODAY`, which was measured |
| `OFFSET` | 1 to 167 | 0 | 0 to 0.0493 | 0 | **measured** |
| `OR` | 7.03 to 167 | 0 | 0 to 0.0493 | 0 | `AND`, which was measured |
| `PERCENTILE` | 22.4 to 68.6 | 27.5 to 84.4 | 0 to 0.0493 | 0 | **measured** |
| `PERCENTILE.INC` | 22.4 to 68.6 | 27.5 to 84.4 | 0 to 0.0493 | 0 | `PERCENTILE`, which was measured |
| `PRODUCT` | 12.4 to 37.9 | 0.696 to 2.13 | 0 to 0.0493 | 0 | `SUM`, which was measured |
| `PRODUCT`, the area grows from row to row | 0 | 0.889 to 2.72 | 0 to 0.0493 | 0 | `SUM`, the area grows from row to row, which was measured |
| `PROPER` | 1 to 167 | 0 | 0 to 0.0493 | 0 | `TRIM`, which was measured |
| `QUARTILE` | 22.4 to 68.6 | 27.5 to 84.4 | 0 to 0.0493 | 0 | `PERCENTILE`, which was measured |
| `RAND` | 421 to 1,288 | 0 | 0 to 0.0493 | 0 | `TODAY`, which was measured |
| `RANK` | 17.2 to 52.7 | 2.73 to 8.36 | 0 to 0.0493 | 0 | **measured** |
| `RANK.EQ` | 17.2 to 52.7 | 2.73 to 8.36 | 0 to 0.0493 | 0 | `RANK`, which was measured |
| `RIGHT` | 32.3 to 98.8 | 0 | 0 to 0.0493 | 0 | `LEFT`, which was measured |
| `ROUND` | 9.34 to 32.3 | 0 | 0 to 0.0493 | 0 | **measured** |
| `ROUNDDOWN` | 9.93 to 30.4 | 0 | 0 to 0.0493 | 0 | `ROUND`, which was measured |
| `ROUNDUP` | 9.93 to 30.4 | 0 | 0 to 0.0493 | 0 | `ROUND`, which was measured |
| `ROW` | 1 to 167 | 0 | 0 to 0.0493 | 0 | **measured** |
| `ROWS` | 1 to 167 | 0 | 0 to 0.0493 | 0 | `ROW`, which was measured |
| `SEARCH` | 23.4 to 71.5 | 0 | 0 to 0.0493 | 0 | **measured** |
| `SMALL` | 22.4 to 68.6 | 21.3 to 65.4 | 0 to 0.0493 | 0 | `LARGE`, which was measured |
| `STDEV` | 20.3 to 62.3 | 2.42 to 7.4 | 0 to 0.0493 | 0 | **measured** |
| `STDEV.S` | 20.3 to 62.3 | 2.42 to 7.4 | 0 to 0.0493 | 0 | `STDEV`, which was measured |
| `SUBSTITUTE` | 8.63 to 167 | 0 | 0 to 0.0493 | 0 | **measured** |
| `SUM`, the area grows from row to row | 0 | 0.889 to 2.72 | 0 to 0.0493 | 0 | **measured** |
| `SUMIF`, an equal value | 0 | 1.38 to 4.22 | 0 to 0.0493 | 0 | **measured** |
| `SUMIF`, the area grows from row to row | 32.1 to 98.4 | 6.04 to 18.5 | 0 to 0.0493 | 0 | **measured** |
| `SUMIFS`, an equal value | 0 | 0.889 to 2.72 | 0 to 0.0493 | 0 | **measured** |
| `SUMPRODUCT` | 20.6 to 63.2 | 3.44 to 10.5 | 0 to 0.0493 | 0 | **measured** |
| `TEXT` | 482 to 1,476 | 0 | 0 to 0.0493 | 0 | **measured** |
| `TEXTJOIN` | 28.5 to 87.4 | 0 | 0 to 0.0493 | 0 | **measured** |
| `TODAY` | 421 to 1,288 | 0 | 0 to 0.0493 | 0 | **measured** |
| `TRIM` | 1 to 167 | 0 | 0 to 0.0493 | 0 | **measured** |
| `UPPER` | 1 to 167 | 0 | 0 to 0.0493 | 0 | `TRIM`, which was measured |
| `VALUE` | 28.2 to 86.5 | 0 | 0 to 0.0493 | 0 | **measured** |
| `VLOOKUP`, a pattern with * or ? | 56.7 to 174 | 12.2 to 37.3 | 0 to 0.0493 | 0 | **measured** |
| `VLOOKUP`, exact search | 1 to 625 | 0 | 0 to 0.0493 | 483 to 1,480 | **measured** |
| `VLOOKUP`, exact search among numbers | 524 to 1,604 | 0 | 0 to 0.0493 | 345 to 1,055 | **measured** |
| `VLOOKUP`, search in a sorted list | 1,230 to 3,768 | 0 | 0 to 0.0493 | 0 | **measured** |
| `WORKDAY` | 27.9 to 85.3 | 0 | 0 to 0.0493 | 0 | `NETWORKDAYS`, which was measured |
| `XLOOKUP`, exact search | 1 to 625 | 0 | 0 to 0.0493 | 519 to 1,591 | **measured** |
| `YEAR` | 3.38 to 10.3 | 0 | 0 to 0.0493 | 0 | `MONTH`, which was measured |
| array IF | 22.9 to 70.3 | 19.4 to 59.4 | 0 to 0.0493 | 0 | **measured** |
| array compare number | 22.7 to 69.5 | 6.25 to 19.2 | 0 to 0.0493 | 0 | **measured** |
| array compare text | 17.5 to 53.5 | 0 | 0 to 0.0493 | 0 | **measured** |
| array empty | 0 | 3.04 to 9.3 | 0 to 0.0493 | 0 | **measured** |
| array math | 22.4 to 68.5 | 7.34 to 22.5 | 0 to 0.0493 | 0 | **measured** |
| join | 1 to 167 | 0 | 0 to 0.0493 | 0 | **measured** |

## Other numbers

- Other computers: 0.8 to 8 times as long as the computer of the measurement (own estimate).
- All cores together: 3.92 to 6.63 times as fast as one core (measured).
- Excel for Windows keeps an index for exact searches from build 10827 on, and for conditions from build 12827 on ([Microsoft](https://learn.microsoft.com/en-us/office/vba/excel/concepts/excel-performance/excel-performance-and-limit-improvements)).
- A wait is felt from 100 ms on, and always above 1,000 ms. After a single change: from 100 ms on, always above 300 ms.

## Where the estimates come from

- [Full column references and the used range](https://fastexcel.wordpress.com/2015/12/12/excel-full-column-references-and-used-range-good-idea-or-bad-idea/), FastExcel, 2015
- [Improving calculation performance](https://learn.microsoft.com/en-us/office/vba/excel/concepts/excel-performance/excel-improving-calculation-performance), Microsoft
- [Performance and limit improvements](https://learn.microsoft.com/en-us/office/vba/excel/concepts/excel-performance/excel-performance-and-limit-improvements), Microsoft

The reason for each line stands in [`crates/core/prices.tsv`](../crates/core/prices.tsv). The command line takes another list with `--prices FILE`.

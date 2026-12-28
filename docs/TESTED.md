# What was tested, and where

"The whole way" is [tests/way.mjs](../tests/way.mjs): open the page, choose a file, read the first sentence and the share of the slowest column, type an own time and press a button at once, choose another Excel, see the table, save the card, copy, change the language, drop two versions and swap them, answer the steps outside the file, open a damaged file and go back. During all of this a small server counts who asks, and nobody may ask. Then the page is kept on the disk, opened from there without a server, and reads a file.

| Browser | System | Day | Result |
|---|---|---|---|
| Chrome 159 | macOS 27.3 | 2026-12-28 | 162 right, 0 wrong |
| The engine of Safari 27.3 (not the program Safari itself) | macOS 27.3 | 2026-12-28 | 162 right, 0 wrong |
| The engine of Safari 27.2 | macOS 26.7.3, at GitHub | 2026-12-28 | 162 right, 0 wrong |
| Safari 27.2, the program itself | macOS 26.7.3, at GitHub | 2026-12-28 | 130 right, 7 wrong, see below |
| Chrome 159 | Ubuntu 26.04 | 2026-12-28 | 162 right, 0 wrong |
| Firefox 162 | Ubuntu 26.04 | 2026-12-28 | 162 right, 0 wrong |
| Edge 159 | Windows Server 2025 | 2026-12-28 | 162 right, 0 wrong |
| A phone | | | not yet |

**What was wrong in the program Safari:** on GitHub's computer it gave no picture of the card back, and the page said nothing. Since then the page tries a second way, and says so when both fail. Everything else came from the driver that Apple gives away for tests: it puts files into the page that cannot be read, opens no pages from the disk, and writes style attributes that our page forbids. In the engine of Safari, where the test chooses its files in the window for files like a person, none of this happens.

Since the first version, GitHub runs the same test in Chrome, Edge, Firefox and Safari with every change ([check.yml](../.github/workflows/check.yml)).

| In the real Excel | System | Day | Result |
|---|---|---|---|
| What each kind of work costs, and which columns of six workbooks need the most time | Excel 16.118.1 for Mac, macOS 27.3 | 2026-12-28 | our first guess was right in 1 of 6 workbooks, the measured prices in 5. SlowColumn with these prices: the slowest column stood in the first sentence in 6 of 6 ([more](prices.md)) |
| Both in Excel for Windows | | | not yet |
| The workbooks of `proof-workbooks`: does the new formula give the same result? | Excel 16.118 for Mac, macOS 27.3 | 2026-12-28 | all six kinds of formulas confirmed. Of 94 lines, 69 hold an expectation of our model, and all 69 came out like that, after we had repaired the model for three of them (two because Excel compares numbers by 15 digits). The other 25 were open questions: 22 times the same result, 3 times another one, and those three cases were refused already. The workbooks were made again and opened once more: cell B1 says 0 in both, so Excel agrees with every line |
| The twelve practice files, their repaired copies, and the example, in both languages: 46 files | Excel 16.118.1 for Mac, macOS 27.3 | 2026-12-28 | all 46 open as they are, with their formulas and without a word about repairs. For the file with links to other files Excel asks, as always, whether it should update them |

## When GitHub has no free Mac

The page is published only when Safari has passed. If no Mac is free for a long time, a person does it on a Mac:

1. Load the folder `site` from the last run of the workflow, and unpack it.
2. `node tests/way.mjs site webkit` goes the whole way in the engine of Safari and prints a line for the table above. Put it in.
3. For the program Safari itself: Safari > Settings > Developer, switch on "Allow remote automation", then `node tests/way.mjs site safari`. Afterwards switch it off again.
4. Start the workflow by hand with `without_safari`.

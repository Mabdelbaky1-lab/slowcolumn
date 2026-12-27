# What was tested, and where

"The whole way" is [tests/way.mjs](../tests/way.mjs): open the page, choose a file, read the first sentence and the share of the slowest column, type an own time and press a button at once, choose another Excel, see the table, save the card, copy, change the language, drop two versions and swap them, answer the steps outside the file, open a damaged file and go back. During all of this a small server counts who asks, and nobody may ask. Then the page is kept on the disk, opened from there without a server, and reads a file.

| Browser | System | Day | Result |
|---|---|---|---|
| Chrome 159 | macOS 27.3 | 2026-12-28 | 162 right, 0 wrong |
| The engine of Safari 27.3 (not the program Safari itself) | macOS 27.3 | 2026-12-28 | 162 right, 0 wrong |
| Safari | macOS | | not yet |
| Firefox | Linux | | not yet |
| Edge | Windows | | not yet |
| A phone | | | not yet |

Since the first version, GitHub runs the same test in Chrome, Edge, Firefox and Safari with every change ([check.yml](../.github/workflows/check.yml)).

**Not tested in the real Excel yet:** the price of each kind of work, the workbooks of `proof-workbooks`, and the twelve practice files with their repaired copies. Until then the page calls its times an estimate and shows no new formula.

## When GitHub has no free Mac

The page is published only when Safari has passed. If no Mac is free for a long time, a person does it on a Mac:

1. Load the folder `site` from the last run of the workflow, and unpack it.
2. Safari > Settings > Developer: switch on "Allow remote automation". Afterwards switch it off again.
3. `node tests/way.mjs site safari` prints a line for the table above. Put it in.
4. Start the workflow by hand with `without_safari`.

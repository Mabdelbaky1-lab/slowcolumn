# What happens to your file

[العربية](PRIVACY.ar.md)

**It stays on your computer.** Your browser reads it inside the page. Nothing of it is sent, and nothing of it is stored.

## What the page promises, and how you can check it

| Promise | How it is kept | Check it yourself |
|---|---|---|
| Your file is not uploaded | The first lines of the page hold a rule for the browser: `connect-src 'none'`. With it the browser refuses every connection that the page could try to make, also from the part that reads your file | Open the page, switch off your internet, then open your file. Or press <kbd>F12</kbd>, choose Network, and open your file: no request to any website appears |
| Nothing is stored | No cookies, no storage of the browser, no database. When you close the page, everything is gone | <kbd>F12</kbd>, Application (in Firefox and Safari: Storage) |
| No name in your history | The title and the address of the page hold only our own words, never the name of your file or of a sheet. The steps for the Back button hold only the name of a screen, such as "answer" | Look at the history of your browser |
| Nobody watches you | No statistics, no trackers, no parts from other sites. Fonts, engine and examples stand inside the page | Network, as above |
| Your file is not changed | The page has no way to write into it | Compare the date of the file |

These promises are tested with every change, in Chrome, Edge, Firefox and Safari: a small server counts who asks, and it must count nobody. Somebody who could run a program inside the page tries thirteen ways to send something, and all of them must be blocked. The tests: [way.mjs](../tests/way.mjs), [no-request.mjs](../tests/no-request.mjs), [attack.mjs](../tests/attack.mjs).

## What can leave the page, and only when you do it

- **The card** ("Share this answer"). Without names it holds column letters, the number of sheets, shares, times and kinds of formulas: no name, no heading, nothing out of your cells. **Somebody who knows the file could still recognise it by its shape.** You can switch names on; then the window says so.
- **The question for your IT team.** It holds the size of the file, the number of its sheets and formulas, and what you tried.
- **The page for your manager.** At the beginning it shows the file name, sheet names, headings and formulas, because your manager knows the file. The line above it says so, and one switch takes them off.
- **The practice files** are loaded from the website when you press "Download" or "Repaired copy". The rest of that page is loaded already.

## What we do not promise

- **GitHub hosts this page and so sees that somebody opened it**, as every host does: your internet address, the time, and the kind of browser. It never sees your file. If you do not want that either, save the page once and open it from your disk.
- The page cannot protect you from programs on your own computer, such as extensions of your browser.
- When you follow a link to another page, that page has its own rules. This page has only links to this project on GitHub.

## Is the page made from the code that everybody can read?

At the end of the page stands its version, with the first signs of the commit. Build this commit (`node tools/build.mjs`) and compare `site/SHA256SUMS` with the file [SHA256SUMS](https://mabdelbaky1-lab.github.io/slowcolumn/SHA256SUMS) of the page. GitHub also confirms from which commit the page was made: `gh attestation verify SHA256SUMS --repo Mabdelbaky1-lab/slowcolumn`.

## The command

`slowcolumn` reads the file that you name and writes its answer into the terminal. It has no code for a connection. The normal text shows names and formulas; `--json` shows only numbers and column letters, unless you ask for more with `--show`.

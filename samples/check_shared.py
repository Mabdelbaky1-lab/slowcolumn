#!/usr/bin/env python3
"""Excel never writes a "shared" formula that points to another sheet. When a file has one, Excel asks whether it should repair the file, and throws all these formulas
away. Seen in the real Excel for Mac 16.118.1 on 27 December 2026: twelve of twelve such columns were lost, and no other one.
   use: check_shared.py FILE-OR-FOLDER ...   ends with 1 when a workbook has one"""
import os, re, sys, zipfile
from html import unescape
bad = n = 0
for place in sys.argv[1:]:
    files = [place] if os.path.isfile(place) else [os.path.join(d, f) for d, _, fs in os.walk(place) if os.path.basename(d) != 'nasty' for f in sorted(fs) if f.endswith(('.xlsx', '.xlsm'))]  # nasty: damaged on purpose, for a test, never given to people
    for path in files:
        n += 1
        with zipfile.ZipFile(path) as z:
            for part in z.namelist():
                if not re.fullmatch(r'xl/worksheets/[^/]+\.xml', part):
                    continue
                found = [unescape(t) for a, t in re.findall(r'<f([^>]*)>([^<]*)</f>', z.read(part).decode('utf-8')) if 't="shared"' in a and ('!' in unescape(t) or '[' in unescape(t))]
                if found:
                    bad += 1
                    print('BAD  %s, %s: %s' % (os.path.basename(path), part.split('/')[-1], found[0][:90]))
print('%d workbooks, %d sheets with a shared formula that points somewhere else' % (n, bad))
sys.exit(bad > 0)

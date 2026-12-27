#!/usr/bin/env python3
"""What the first pages show is what the program says, and every link to a file of this project leads somewhere.   python3 -I tests/readme.py PROGRAM samples/out
A block that begins with "$ PROGRAM FILE" is asked again. FILE is example.xlsx, our example. "..." in the block stands for the rest."""
import glob, json, os, re, subprocess, sys
ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
program, out = (os.path.abspath(a) for a in sys.argv[1:3])
name = json.load(open(os.path.join(ROOT, 'project.json'), encoding='utf-8'))['command']
bad = asked = links = 0


def wrong(*what):
    global bad
    bad += 1
    print('BAD ', *what)


for page in sorted(glob.glob(os.path.join(ROOT, '*.md')) + glob.glob(os.path.join(ROOT, 'docs', '*.md'))):
    text, here = open(page, encoding='utf-8').read(), os.path.relpath(page, ROOT)
    for block in re.findall(r'```console\n(.*?)```', text, re.S):
        order, _, shown = block.partition('\n')
        words = order.split()
        if words[:2] != ['$', name]:
            wrong(here, 'a block that does not begin with the command:', order)
            continue
        said = subprocess.run([program, *(os.path.join(out, 'example', 'example.en.xlsx') if w == 'example.xlsx' else w for w in words[2:])], stdout=subprocess.PIPE, env={'LC_ALL': 'en_US.UTF-8', 'NO_COLOR': '1'})
        said, asked = said.stdout.decode().replace('example.en.xlsx', 'example.xlsx').strip('\n'), asked + 1
        parts = [p.strip('\n') for p in re.split(r'^ *\.\.\.$', shown, flags=re.M)]
        if not said.startswith(parts[0]) or (len(parts) == 1 and said != parts[0]) or not parts[0].strip():
            wrong(here, order, '\n---- shown\n%s\n---- said\n%s' % (shown, said[:1500]))
    text = re.sub(r'```.*?```', '', text, flags=re.S)
    for to in re.findall(r'\]\(([^)\s]+)\)|(?:src|srcset|href)="([^"]+)"', text):
        to = (to[0] or to[1]).split('#')[0]
        if to and not re.match(r'https?:|mailto:', to):
            links += 1
            if not os.path.exists(os.path.join(os.path.dirname(page), to)):
                wrong(here, 'leads nowhere:', to)
print(asked, 'orders asked again,', links, 'links,', bad, 'wrong')
sys.exit(bad > 0 or asked < 2)

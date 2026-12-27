#!/usr/bin/env python3
"""The name of the tool stands in project.json and in the few places below, and nowhere else.
   python3 -I tools/rename.py --check                                      ends with 1 when it stands anywhere else, or when a place does not agree with project.json
   python3 -I tools/rename.py NAME ARABIC-NAME COMMAND [ACCOUNT]           writes the new name into all places. The repository is called like the command.
Afterwards the module, the page and all pictures have to be made again."""
import json, os, re, subprocess, sys
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
# Whole files in which the name may stand. In all others it is a mistake.
FREE = re.compile(r'^(README(\.ar)?\.md|CHANGELOG\.md|SECURITY\.md|docs/.*|\.github/workflows/release\.yml)$')
read = lambda p: open(os.path.join(ROOT, p), encoding='utf-8', newline='').read()


def write(p, s):
    open(os.path.join(ROOT, p), 'w', encoding='utf-8', newline='').write(s)


def files():
    out = subprocess.run(['git', '-C', ROOT, 'ls-files', '-z', '--cached', '--others', '--exclude-standard'], stdout=subprocess.PIPE, check=True).stdout.decode()
    for p in sorted(set(out.split('\0')) - {''}):
        try:
            yield p, read(p)
        except (UnicodeDecodeError, FileNotFoundError):
            pass


def check():
    is_, bad = json.loads(read('project.json')), []
    address = re.sub(r'^https://|/$', '', is_['address'])
    texts = {l.split(',')[0]: l for l in read('texts.csv').split('\n')}
    if not texts['app.name'].startswith('app.name,%s,%s,' % (is_['name'], is_['arabic_name'])):
        bad.append('texts.csv, app.name')
    if not texts['app.address'].startswith('app.address,%s,%s,' % (address, address)):
        bad.append('texts.csv, app.address')
    if '[[bin]]\nname = "%s"' % is_['command'] not in read('crates/cli/Cargo.toml'):
        bad.append('crates/cli/Cargo.toml, [[bin]]')
    if is_['repository'] != 'https://github.com/%s/%s' % (is_['account'], is_['command']) or address != '%s.github.io/%s' % (is_['account'].lower(), is_['command']):
        bad.append('project.json: repository or address does not fit to account and command')
    words = re.compile('|'.join(re.escape(is_[k]) for k in ('name', 'command', 'account')), re.I)
    for p, s in files():
        if FREE.match(p) or p == 'project.json':
            continue
        for i, l in enumerate(s.split('\n'), 1):
            own = p == 'texts.csv' and l.startswith(('app.name,', 'app.address,')) or p == 'crates/cli/Cargo.toml' and l == 'name = "%s"' % is_['command']
            if words.search(p + ' ' + l if i == 1 else l) and not own:
                bad.append('%s, line %d: %s' % (p, i, l.strip()[:90]))
    print('\n'.join('BAD  ' + b for b in bad) or 'the name stands only where it may')
    return bool(bad)


def rename(name, arabic, command, account=None):
    old = json.loads(read('project.json'))
    account = account or old['account']
    new = {'name': name, 'arabic_name': arabic, 'command': command, 'account': account, 'repository': 'https://github.com/%s/%s' % (account, command), 'address': 'https://%s.github.io/%s/' % (account.lower(), command)}
    # The longest first, all in one step: a new word is never replaced again
    pairs = {old['account'] + '/' + old['command']: account + '/' + command, old['account'].lower() + '.github.io/' + old['command']: account.lower() + '.github.io/' + command, old['name']: name, old['arabic_name']: arabic, old['command']: command}
    any_ = re.compile('|'.join(re.escape(k) for k in sorted(pairs, key=len, reverse=True)))
    change = lambda s: any_.sub(lambda m: pairs[m[0]], s)
    for p, s in files():
        if FREE.match(p):
            t = change(s)
        elif p == 'texts.csv':
            t = '\n'.join(change(l) if l.startswith(('app.name,', 'app.address,')) else l for l in s.split('\n'))
        elif p == 'crates/cli/Cargo.toml':
            t = s.replace('[[bin]]\nname = "%s"' % old['command'], '[[bin]]\nname = "%s"' % command)
        else:
            continue
        if t != s:
            write(p, t)
            print('changed ', p)
    write('project.json', json.dumps(new, ensure_ascii=False, indent=2) + '\n')
    return check()


if __name__ == '__main__':
    if sys.argv[1:] == ['--check']:
        sys.exit(check())
    if not 4 <= len(sys.argv) <= 5:
        sys.exit(__doc__)
    sys.exit(rename(*sys.argv[1:]))

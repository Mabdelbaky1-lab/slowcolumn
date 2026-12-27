#!/usr/bin/env python3
"""The name of the tool stands only where tools/rename.py writes it. In a copy of the last commit the tool gets another name and then its old one again: nothing may be left of either.
   python3 -I tests/names_agree.py"""
import json, os, subprocess, sys, tempfile
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
old = json.load(open(os.path.join(ROOT, 'project.json'), encoding='utf-8'))
bad = 0


def must(ok, what, more=''):
    global bad
    bad += not ok
    print('ok  ' if ok else 'BAD ', what, more)


with tempfile.TemporaryDirectory() as folder:
    copy = os.path.join(folder, 'copy')
    subprocess.run(['git', 'clone', '-q', '--no-hardlinks', ROOT, copy], check=True)
    rename = lambda *words: subprocess.run([sys.executable, '-I', os.path.join(copy, 'tools', 'rename.py'), *words], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    git = lambda *words: subprocess.run(['git', '-C', copy, *words], stdout=subprocess.PIPE).stdout.decode()
    r = rename('--check')
    must(r.returncode == 0, 'the name stands only where it may', r.stdout.decode())
    r = rename('Test' + 'name', 'اسم للتجربة', 'test' + 'name', 'Test-' + 'Account')  # in two halves, so that this file does not hold the new name
    must(r.returncode == 0, 'another name', '' if r.returncode == 0 else r.stdout.decode())
    rest = git('grep', '-il', '-e', old['name'], '-e', old['arabic_name'], '-e', old['account'])
    must(not rest, 'nothing is left of the old name', rest)
    must(len(git('status', '--porcelain').split('\n')) > 5, 'and it was really changed')
    r = rename(old['name'], old['arabic_name'], old['command'], old['account'])
    left = git('status', '--porcelain')
    must(r.returncode == 0 and not left, 'back again: every file is as it was', left)
print(bad, 'wrong')
sys.exit(bad > 0)

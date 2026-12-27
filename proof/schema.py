"""Does an answer have the form of report.schema.json? A small validator for the few words that this schema uses."""
import json, os, re
HERE = os.path.dirname(os.path.abspath(__file__))
SCHEMA = json.load(open(os.path.join(HERE, '..', 'crates', 'core', 'report.schema.json'), encoding='utf-8'))
KIND = {'object': dict, 'array': list, 'string': str, 'boolean': bool, 'null': type(None)}


def fits(x, s, at='$'):
    """Gives back the first mistake or None."""
    if '$ref' in s:
        return fits(x, SCHEMA['$defs'][s['$ref'].split('/')[-1]], at)
    if 'const' in s:
        return None if x == s['const'] else '%s: %r' % (at, x)
    if 'enum' in s:
        return None if x in s['enum'] else '%s: %r is not in the list' % (at, x)
    if 'oneOf' in s:
        tries = [fits(x, o, at) for o in s['oneOf']]
        return None if tries.count(None) == 1 else (tries[0] if at == '$' and 'problem' not in x else '%s: %r fits %d forms' % (at, str(x)[:80], tries.count(None)))
    types = s['type'] if isinstance(s['type'], list) else [s['type']]
    ok = any((t == 'integer' and isinstance(x, int) and not isinstance(x, bool)) or (t == 'number' and isinstance(x, (int, float)) and not isinstance(x, bool)) or (t in KIND and isinstance(x, KIND[t])) for t in types)
    if not ok:
        return '%s: %r is not %s' % (at, str(x)[:60], types)
    if 'minimum' in s and isinstance(x, (int, float)) and x < s['minimum']:
        return '%s: %r too small' % (at, x)
    if 'pattern' in s and isinstance(x, str) and not re.search(s['pattern'], x):
        return '%s: %r has another form' % (at, x)
    if isinstance(x, dict):
        for k in s.get('required', []):
            if k not in x:
                return '%s.%s is missing' % (at, k)
        for k, v in x.items():
            free = s.get('additionalProperties')
            if k not in s.get('properties', {}) and not isinstance(free, dict):
                return '%s.%s is not in the schema' % (at, k)
            e = fits(v, s.get('properties', {}).get(k, free), '%s.%s' % (at, k))
            if e:
                return e
    if isinstance(x, list):
        for i, v in enumerate(x):
            e = fits(v, s['items'], '%s[%d]' % (at, i))
            if e:
                return e

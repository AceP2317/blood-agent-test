from collections import defaultdict
from datetime import date


def solve(f):
    """Splits the log by run number first, then walks each number's own lines."""
    by_number = defaultdict(list)
    for line in f['jobs.log'].split('\n'):
        w = line.split(' ')
        if len(w) != 5:
            continue
        h, m, s = w[1].split(':')
        second = date(*map(int, w[0].split('-'))).toordinal() * 86400 + int(h) * 3600 + int(m) * 60 + int(s)
        if w[2] == 'START' and w[4].startswith('id='):
            by_number[w[4][3:]].append((second, w[3], None))
        elif w[2] == 'END' and w[3].startswith('id='):
            by_number[w[3][3:]].append((second, None, w[4].split('=')[1]))
    ended, lost, names, stray = defaultdict(list), defaultdict(int), set(), 0
    for entries in by_number.values():
        entries.append((0, '', None))
        going = None
        for second, name, status in entries:
            if status is not None:
                if going is None:
                    stray += 1
                else:
                    ended[going[1]].append((second - going[0], status))
                going = None
            else:
                if going is not None:
                    lost[going[1]] += 1
                going = (second, name)
                names.add(name)
    out = []
    for n in sorted(names - {''}):
        runs = ended[n]
        out.append(f'{n} finished={len(runs)} failed={len([1 for r in runs if r[1] == "fail"])} longest={max(r[0] for r in runs) if runs else "-"} unfinished={lost[n]}')
    return '\n'.join(out + [f'stray ends: {stray}']) + '\n'

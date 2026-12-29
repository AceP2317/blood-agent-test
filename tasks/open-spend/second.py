import re
from itertools import groupby

LINE = re.compile(r'^[^,]*,[^,]*,\s*(\S+)\s*,\s*(\d+)\s*,\s*(\d+)(?:\.(\d*))?\s*,\s*open\s*$', re.M)


def money(units):  # units are ten-thousandths
    cents, rest = divmod(units, 100)
    cents += rest >= 50
    return '%d.%02d' % divmod(cents, 100)


def solve(f):
    found = sorted((v, int(q) * int(w + (d or '').ljust(4, '0'))) for v, q, w, d in LINE.findall(f['lines.csv']))
    vendors = []
    for v, group in groupby(found, key=lambda x: x[0]):
        values = [x[1] for x in group]
        vendors.append((v, len(values), sum(values)))
    vendors.sort(key=lambda x: x[2], reverse=True)  # stable, so equal totals stay in vendor order
    vendors.append(('TOTAL', len(found), sum(x[1] for x in found)))
    return ''.join(f'{v},{n},{money(t)}\n' for v, n, t in vendors)

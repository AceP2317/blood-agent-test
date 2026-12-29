import calendar
import re
import time
from bisect import bisect_left

ENTRY = re.compile(r'^(\S+) ERROR (\S+) ', re.M)


def solve(f):
    """For every entry, counts how many of its service's entries fall in the 60 seconds that it opens."""
    entries = {}
    for at, service in ENTRY.findall(f['service.log']):
        entries.setdefault(service, []).append(calendar.timegm(time.strptime(at, '%Y-%m-%dT%H:%M:%S')))
    rows = []
    for service in sorted(entries):
        s = sorted(entries[service])
        counts = [(bisect_left(s, t + 60) - bisect_left(s, t), -t) for t in s]
        most, start = max(counts)
        if most > 2:
            rows.append((most, f'{service} {most} {time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime(-start))}'))
    rows.sort(key=lambda r: r[0], reverse=True)  # stable, so equal counts stay in name order
    return '\n'.join(r[1] for r in rows) + '\n' if rows else 'no bursts\n'

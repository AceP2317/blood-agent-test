import re
from collections import Counter


def solve(f):
    seen = Counter()
    for line in f['app.log'].splitlines():
        _, level, message = line.split(' ', 2)
        if level != 'INFO':
            seen[re.sub('[0-9]+', '#', re.sub('"[^"]*"', '"*"', message)), level] += 1
    top = sorted(seen.items(), key=lambda x: (-x[1], x[0]))[:5]
    return ''.join(f'{n:5d} {level} {shape}\n' for (shape, level), n in top)

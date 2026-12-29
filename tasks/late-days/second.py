from collections import defaultdict
from decimal import ROUND_HALF_UP, Decimal


def serial(text):
    """Days since a fixed start, counted by hand: whole years, then whole months, then days."""
    y, m, d = map(int, text.split('-'))
    leap = lambda x: x % 4 == 0 and (x % 100 != 0 or x % 400 == 0)
    lengths = [31, 29 if leap(y) else 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    return sum(366 if leap(x) else 365 for x in range(2000, y)) + sum(lengths[:m - 1]) + d


def solve(f):
    days, waiting = defaultdict(list), defaultdict(int)
    for row in f['receipts.csv'].strip().split('\n')[1:]:
        c = row.split(',')
        month = c[2].rsplit('-', 1)[0]
        waiting[month] += c[3] == ''
        if c[3]:
            days[month].append(serial(c[3]) - serial(c[2]))
    lines = []
    for month in sorted(waiting):
        d = days[month]
        late = [x for x in d if x > 0]
        share = (Decimal(100 * (len(d) - len(late))) / len(d)).quantize(Decimal('0.1'), ROUND_HALF_UP) if d else '-'
        lines.append(f'{month} received={len(d)} late={len(late)} ontime={share} worst={max(late, default=0)} open={waiting[month]}\n')
    return ''.join(lines)

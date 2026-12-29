import csv
import io
from fractions import Fraction


def solve(f):
    table = list(csv.reader(io.StringIO(f['stock.csv'])))[1:]
    low = []
    for part, words, have, use in table:
        if int(use):
            cover = Fraction(max(0, int(have)), int(use))
            if cover < 10:
                low.append((cover, part, words))
    low.sort()
    return ''.join(f'{p}|{w}|{int(c * 10) // 10}.{int(c * 10) % 10}\n' for c, p, w in low) + f'{len(low)} of {len(table)} parts under 10 days\n'

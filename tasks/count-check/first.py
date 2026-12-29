import csv
from collections import Counter


def solve(f):
    book = {(r['part'], r['bin']): (int(r['qty']), int(r['unit_cost_cents'])) for r in csv.DictReader(f['book.csv'].splitlines())}
    count = Counter()
    for r in csv.DictReader(f['count.csv'].splitlines()):
        count[r['part'], r['bin']] += int(r['qty'])
    money = lambda c: f'{"-" if c < 0 else ""}{abs(c) // 100}.{abs(c) % 100:02d}'
    known, unknown = [], []
    for key, n in count.items():
        if key in book and n != book[key][0]:
            known.append((-abs((n - book[key][0]) * book[key][1]), key, n))
        elif key not in book and n:
            unknown.append((key, n))
    out, net = [], 0
    for _, key, n in sorted(known):
        value = (n - book[key][0]) * book[key][1]
        net += value
        out.append(f'{key[0]},{key[1]},{book[key][0]},{n},{n - book[key][0]},{money(value)}')
    out += [f'{k[0]},{k[1]},0,{n},{n},?' for k, n in sorted(unknown)]
    return '\n'.join(out + [f'net {money(net)}', f'uncounted {len(set(book) - set(count))}']) + '\n'

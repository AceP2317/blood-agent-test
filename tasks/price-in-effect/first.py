import csv


def solve(f):
    prices = {}
    for i, r in enumerate(csv.DictReader(f['prices.csv'].splitlines())):
        prices.setdefault(r['part'], []).append((r['from'], int(r['min_qty']), i, r['price']))
    out, total, missing = [], 0, 0
    for r in csv.DictReader(f['orders.csv'].splitlines()):
        fits = [p for p in prices.get(r['part'], []) if p[0] <= r['date'] and p[1] <= int(r['qty'])]
        if not fits:
            missing += 1
            out.append(f'{r["order"]},{r["part"]},none,none')
            continue
        price = max(fits)[3]
        cents = int(price.replace('.', '')) * int(r['qty'])
        total += cents
        out.append(f'{r["order"]},{r["part"]},{price},{cents // 100}.{cents % 100:02d}')
    return '\n'.join(out + [f'total {total // 100}.{total % 100:02d}', f'unpriced {missing}']) + '\n'

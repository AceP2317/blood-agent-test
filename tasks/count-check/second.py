from decimal import Decimal


def solve(f):
    """One merged table, keyed by the part and bin text, with every fact about the pair in it."""
    table = {}
    for line in f['book.csv'].split('\n')[1:-1]:
        part, place, qty, cents = line.split(',')
        table[part, place] = dict(book=int(qty), cost=Decimal(cents) / 100, counted=None)
    for line in f['count.csv'].split('\n')[1:-1]:
        part, place, qty = line.split(',')
        row = table.setdefault((part, place), dict(book=0, cost=None, counted=None))
        row['counted'] = (row['counted'] or 0) + int(qty)
    lines, net = [], Decimal('0.00')
    for key in sorted(table):
        row = table[key]
        if row['counted'] is None or row['counted'] == row['book']:
            continue
        gap = row['counted'] - row['book']
        value = None if row['cost'] is None else (gap * row['cost']).quantize(Decimal('0.01'))
        net += value or 0
        text = ','.join([*key, str(row['book']), str(row['counted']), str(gap), '?' if value is None else str(value)])
        lines.append((1, 0, text) if value is None else (0, -abs(value), text))
    lines.sort(key=lambda x: x[:2])  # stable, so ties stay in part and bin order
    missed = sum(row['counted'] is None for row in table.values())
    return ''.join(x[2] + '\n' for x in lines) + f'net {net}\nuncounted {missed}\n'

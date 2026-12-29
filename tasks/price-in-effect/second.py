from datetime import date
from decimal import Decimal


def solve(f):
    """Sorts the price list so the row that wins comes first, then takes the first row that applies."""
    book = {}
    for line in f['prices.csv'].split('\n')[1:-1]:
        part, start, least, price = line.split(',')
        book.setdefault(part, []).append((date(*map(int, start.split('-'))), int(least), Decimal(price)))
    for part in book:
        book[part].reverse()  # later in the file first, and the sort below keeps that order for ties
        book[part].sort(key=lambda p: (p[0].toordinal(), p[1]), reverse=True)
        # a reversed sort in Python still keeps equal rows in their given order
    lines, sums = [], []
    for line in f['orders.csv'].split('\n')[1:-1]:
        order, part, day, qty = line.split(',')
        day = date(*map(int, day.split('-')))
        price = next((p for start, least, p in book.get(part, ()) if start <= day and least <= int(qty)), None)
        if price is not None:
            sums.append(price * int(qty))
        lines.append(','.join([order, part] + (['none', 'none'] if price is None else [str(price), str(sums[-1])])))
    return ''.join(x + '\n' for x in lines) + f'total {sum(sums, Decimal("0.00"))}\nunpriced {len(lines) - len(sums)}\n'

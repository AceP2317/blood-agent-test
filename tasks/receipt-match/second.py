from itertools import accumulate


def solve(f):
    """Works out each order line on its own from running totals, then puts the answers back in file order."""
    table = lambda name: [x.split(',') for x in f[name].split('\n')[1:-1]]
    received, wanted = {}, {}
    for po, line, qty in table('receipts.csv'):
        received.setdefault((po, line), []).append(int(qty))
    invoices = table('invoices.csv')
    for i, (_, po, line, qty, _) in enumerate(invoices):
        wanted.setdefault((po, line), []).append((i, int(qty)))
    status, rest = {}, []
    for key in set(received) | set(wanted):
        got = max(0, sum(received.get(key, [])))
        asks = wanted.get(key, [])
        ends = list(accumulate(q for _, q in asks))
        for (i, q), end in zip(asks, ends):
            status[i] = 'matched' if end <= got else f'short {end - got}' if end - q < got else 'no receipt'
        if got > (ends[-1] if ends else 0):
            rest.append((key[0], int(key[1]), got - (ends[-1] if ends else 0)))
    lines = [f'{row[0]}: {status[i]}' for i, row in enumerate(invoices)]
    for kind in ('matched', 'short', 'no receipt'):
        cents = [int(row[4]) for i, row in enumerate(invoices) if status[i].startswith(kind)]
        lines.append('%s %d %d.%02d' % (kind, len(cents), *divmod(sum(cents), 100)))
    return ''.join(x + '\n' for x in lines + ['left %s %d %d' % x for x in sorted(rest)])

from functools import lru_cache


def solve(f):
    """Asks upward: a part's gross need is its own demand plus what each parent's net need passes down."""
    above, asked, shelf = {}, {}, {}
    body = lambda name: f[name].strip().split('\n')[1:]
    for line in body('bom.csv'):
        parent, child, qty = line.split(',')
        above.setdefault(child, []).append((parent, int(qty)))
    for line in body('demand.csv'):
        part, qty = line.split(',')
        asked[part] = asked.get(part, 0) + int(qty)
    for line in body('stock.csv'):
        part, qty = line.split(',')
        shelf[part] = int(qty)

    @lru_cache(None)
    def gross(part):
        return asked.get(part, 0) + sum(q * (gross(p) - taken(p)) for p, q in above.get(part, []))

    def taken(part):
        return min(gross(part), shelf.get(part, 0))

    parts = sorted(set(above) | set(asked))
    return ''.join('%s gross %d stock %d net %d\n' % (p, gross(p), taken(p), gross(p) - taken(p)) for p in parts if gross(p))

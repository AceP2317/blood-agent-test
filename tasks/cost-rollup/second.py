from decimal import Decimal


def solve(f):
    """Peels the tree from the bottom. A part is worked out once all its children are, and what never gets worked out sits above a loop."""
    kids, parents = {}, {}
    for line in f['bom.csv'].strip().split('\n')[1:]:
        parent, child, qty = line.split(',')
        row = kids.setdefault(parent, {})
        row[child] = row.get(child, 0) + int(qty)
        parents.setdefault(child, set()).add(parent)
    price = dict(x.split(',') for x in f['costs.csv'].strip().split('\n')[1:])
    value, missing = {}, {}
    waiting = {p: len(row) for p, row in kids.items()}
    ready = [c for c in parents if c not in kids]
    while ready:
        part = ready.pop()
        if part in kids:
            missing[part] = set().union(*(missing[c] for c in kids[part]))
            value[part] = sum(value[c] * q for c, q in kids[part].items())
        else:
            missing[part] = set() if part in price else {part}
            value[part] = Decimal(price.get(part, '0.00'))
        for above in parents.get(part, ()):
            waiting[above] -= 1
            if waiting[above] == 0:
                ready.append(above)
    say = lambda p: 'loop' if p not in value else 'incomplete %d' % len(missing[p]) if missing[p] else str(value[p])
    return ''.join(f'{p} {say(p)}\n' for p in sorted(kids))

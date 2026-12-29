from collections import defaultdict
from graphlib import TopologicalSorter


def solve(f):
    table = lambda name: [x.split(',') for x in f[name].splitlines()[1:]]
    children, order = defaultdict(list), TopologicalSorter()
    for p, c, q in table('bom.csv'):
        children[p].append((c, int(q)))
        order.add(c, p)
    stock = {p: int(q) for p, q in table('stock.csv')}
    gross, net = defaultdict(int), {}
    for part, q in table('demand.csv'):
        gross[part] += int(q)
        order.add(part)
    for part in order.static_order():
        net[part] = max(0, gross[part] - stock.get(part, 0))
        for c, q in children[part]:
            gross[c] += net[part] * q
    return ''.join(f'{p} gross {gross[p]} stock {gross[p] - net[p]} net {net[p]}\n' for p in sorted(gross) if gross[p])

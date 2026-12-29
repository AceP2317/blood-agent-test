from collections import defaultdict
from graphlib import TopologicalSorter


def solve(f):
    table = lambda name: [x.split(',') for x in f[name].splitlines()[1:]]
    children, order = defaultdict(list), TopologicalSorter()
    for p, c, q in table('bom.csv'):
        children[p].append((c, int(q)))
        order.add(c, p)
    need, level = defaultdict(int), {}
    for part, q in table('demand.csv'):
        need[part] += int(q)
        level[part] = 0
        order.add(part)
    for part in order.static_order():
        if part in level:
            for c, q in children[part]:
                need[c] += need[part] * q
                level[c] = max(level.get(c, 0), level[part] + 1)
    return ''.join(f'{p},{need[p]},{level[p]}\n' for p in sorted(level) if not children[p])

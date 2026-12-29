from functools import lru_cache


def solve(f):
    """Asks upward: a part's need is its own demand plus what each of its parents needs, remembered once worked out."""
    above, made, asked = {}, set(), {}
    for line in f['bom.csv'].strip().split('\n')[1:]:
        parent, child, qty = line.split(',')
        above.setdefault(child, []).append((parent, int(qty)))
        made.add(parent)
    for line in f['demand.csv'].strip().split('\n')[1:]:
        part, qty = line.split(',')
        asked[part] = asked.get(part, 0) + int(qty)

    @lru_cache(None)
    def need(part):
        return asked.get(part, 0) + sum(q * need(p) for p, q in above.get(part, []))

    @lru_cache(None)
    def depth(part):
        reach = [depth(p) + 1 for p, _ in above.get(part, []) if need(p)]
        return max(reach, default=0)

    bought = sorted((set(above) | set(asked)) - made)
    return ''.join('%s,%d,%d\n' % (p, need(p), depth(p)) for p in bought if need(p))

from collections import defaultdict


def solve(f):
    table = lambda name: [x.split(',') for x in f[name].splitlines()[1:]]
    children = defaultdict(list)
    for p, c, q in table('bom.csv'):
        children[p].append((c, int(q)))
    cost = {p: int(c.replace('.', '')) for p, c in table('costs.csv')}
    done, open_now = {}, set()  # part -> (loop, missing parts, cents)

    def visit(part):
        if part in open_now:
            return True, frozenset(), 0
        if part not in done:
            if part not in children:
                done[part] = (False, frozenset() if part in cost else frozenset([part]), cost.get(part, 0))
            else:
                open_now.add(part)
                loop, missing, cents = False, set(), 0
                for c, q in children[part]:
                    a, b, d = visit(c)
                    loop, cents = loop or a, cents + q * d
                    missing |= b
                open_now.remove(part)
                done[part] = (loop, frozenset(missing), cents)
        return done[part]

    out = ''
    for p in sorted(children):
        loop, missing, cents = visit(p)
        out += f'{p} ' + ('loop' if loop else f'incomplete {len(missing)}' if missing else f'{cents // 100}.{cents % 100:02d}') + '\n'
    return out

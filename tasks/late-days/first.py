from datetime import date


def solve(f):
    months = {}
    for line in f['receipts.csv'].splitlines()[1:]:
        _, _, promised, received = line.split(',')
        m = months.setdefault(promised[:7], [0, 0, 0, 0])
        if not received:
            m[3] += 1
            continue
        days = (date.fromisoformat(received) - date.fromisoformat(promised)).days
        m[0] += 1
        m[1] += days > 0
        m[2] = max(m[2], days)
    out = ''
    for k in sorted(months):
        got, late, worst, waiting = months[k]
        if got:
            tenths = (2000 * (got - late) + got) // (2 * got)
            share = f'{tenths // 10}.{tenths % 10}'
        else:
            share = '-'
        out += f'{k} received={got} late={late} ontime={share} worst={worst} open={waiting}\n'
    return out

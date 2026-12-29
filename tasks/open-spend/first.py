from decimal import ROUND_HALF_UP, Decimal


def solve(f):
    total, count = {}, {}
    for line in f['lines.csv'].splitlines()[1:]:
        if line.strip():
            _, _, vendor, qty, price, status = [x.strip() for x in line.split(',')]
            if status == 'open':
                total[vendor] = total.get(vendor, Decimal(0)) + int(qty) * Decimal(price)
                count[vendor] = count.get(vendor, 0) + 1
    cents = lambda d: str(d.quantize(Decimal('0.01'), ROUND_HALF_UP))
    out = [f'{v},{count[v]},{cents(total[v])}' for v in sorted(total, key=lambda v: (-total[v], v))]
    return '\n'.join(out + [f'TOTAL,{sum(count.values())},{cents(sum(total.values(), Decimal(0)))}']) + '\n'

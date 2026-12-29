from functools import cmp_to_key


def solve(f):
    parts = []
    lines = f['stock.csv'].strip('\n').split('\n')[1:]
    for line in lines:
        part, rest = line.split(',', 1)
        words, have, use = rest.rsplit(',', 2)
        if words.startswith('"'):
            words = words[1:-1].replace('""', '"')
        parts.append((part, words, max(int(have), 0), int(use)))

    def order(a, b):
        left, right = a[2] * b[3], b[2] * a[3]
        return (left > right) - (left < right) or (a[0] > b[0]) - (a[0] < b[0])

    low = sorted((p for p in parts if p[3] > 0 and p[2] < 10 * p[3]), key=cmp_to_key(order))
    out = ['%s|%s|%d.%d' % (p, w, h // u, h % u * 10 // u) for p, w, h, u in low]
    return '\n'.join(out + ['%d of %d parts under 10 days' % (len(low), len(lines))]) + '\n'

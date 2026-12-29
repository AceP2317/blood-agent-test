import csv
from collections import defaultdict


def solve(f):
    left = defaultdict(int)
    for r in csv.DictReader(f['receipts.csv'].splitlines()):
        left[r['po'], int(r['line'])] += int(r['qty'])
    out, sums = [], {'matched': [0, 0], 'short': [0, 0], 'no receipt': [0, 0]}
    for r in csv.DictReader(f['invoices.csv'].splitlines()):
        key, want = (r['po'], int(r['line'])), int(r['qty'])
        have = left[key]
        if have >= want:
            status = text = 'matched'
            left[key] -= want
        elif have > 0:
            status, text = 'short', f'short {want - have}'
            left[key] = 0
        else:
            status = text = 'no receipt'
        sums[status][0] += 1
        sums[status][1] += int(r['amount_cents'])
        out.append(f'{r["invoice"]}: {text}')
    out += [f'{k} {n} {c // 100}.{c % 100:02d}' for k, (n, c) in sums.items()]
    out += [f'left {po} {line} {q}' for (po, line), q in sorted(left.items()) if q > 0]
    return '\n'.join(out) + '\n'

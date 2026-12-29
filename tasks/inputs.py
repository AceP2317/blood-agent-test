"""The hidden inputs of every task, made from one seed. The worked examples are plain files beside each task.

Five cases a task: case 0 holds the odd corners, cases 1 to 3 grow, and case 4 is large.
"""
import random
from datetime import date, datetime, timedelta

SEED = 'blood-agent-lab 2026-12-29'
CASES = 5
ROWS = (8, 40, 120, 400, 20000)


def rows(head, lines):
    return head + '\n' + ''.join(x + '\n' for x in lines)


def decimal(r, whole, places):
    n = r.randrange(1, whole * 10 ** places)
    return f'{n // 10 ** places}.{n % 10 ** places:0{places}d}' if places else str(n)


def open_spend(r, case):
    vendors = [f'V{100 + i}' for i in range(4 + case * 5)]
    out = []
    for i in range(ROWS[case]):
        status = r.choice(['closed', 'canceled']) if case == 0 else r.choice(['open', 'open', 'open', 'closed', 'canceled'])
        f = [f'P{r.randrange(1000, 9999)}', str(r.randrange(1, 30)), r.choice(vendors), str(r.randrange(1, 900)), decimal(r, 400, r.randrange(5)), status]
        out.append(','.join(r.choice(['', '', '', ' ']) + x + r.choice(['', '', '', ' ']) for x in f))
        if r.random() < .03:
            out.append('')
    if case:  # a half cent to round, and two vendors that tie
        out += ['P1,1,V900,1,0.005,open', 'P2,1,V902,3,41.25,open', 'P3,1,V901,1,100,open', 'P3,2,V901,1,23.7500,open']
        r.shuffle(out)
    return {'lines.csv': rows('po,line,vendor,qty,unit_price,status', out)}


def late_days(r, case):
    start, out = date(2023, 11, 20), []
    for i in range(ROWS[case]):
        p = start + timedelta(r.randrange(40 + case * 120))
        got = '' if r.random() < .1 else p + timedelta(r.choice([-3, -1, 0, 0, 0, 1, 2, 5, 11, 34]))
        out.append(f'R{i + 1},V{r.randrange(100, 120)},{p},{got}')
    out += [f'X{i},V1,2027-01-{i + 1:02d},2027-01-{i + (1 if i == 0 else 3):02d}' for i in range(16)]  # 1 of 16 on time is 6.25 percent
    out += ['Y1,V2,2027-03-31,', 'Y2,V2,2027-03-30,', 'Z1,V3,2028-02-28,2028-03-01', 'Z2,V3,2027-02-28,2027-03-01']
    r.shuffle(out)
    return {'receipts.csv': rows('receipt,vendor,promised,received', out)}


def days_of_cover(r, case):
    words = ['bracket', 'left', 'hinge', 'steel, zinc', 'seal', '3/4" pipe', 'cap', 'motor, 12V', 'the "long" screw', 'plate', '"spare"', 'gasket,']
    out = []
    for i in range(ROWS[case]):
        d = ' '.join(r.sample(words, r.randrange(1, 4)))
        if '"' in d or ',' in d or r.random() < .2:
            d = '"' + d.replace('"', '""') + '"'
        use = 0 if r.random() < .1 else r.randrange(1, 60)
        out.append(f'K{r.randrange(10000, 99999)}{i},{d},{r.choice([r.randrange(-20, 1), use * 10, r.randrange(0, 900), r.randrange(0, 900)])},{use}')
    out += ['T2,plain,20,8', 'T1,plain,5,2', 'T3,plain,10,3', 'T4,plain,7,2', 'T5,plain,-4,7', 'T6,plain,0,0', 'T7,plain,999,100', 'T8,plain,50,5']
    r.shuffle(out)
    return {'stock.csv': rows('part,description,on_hand,daily_use', out)}


def job_times(r, case):
    names = ['load-orders', 'nightly-sync', 'price-refresh', 'stock-count', 'archive', 'mail-out', 'cleanup'][:3 + case]
    t, live, out, next_id = datetime(2027, 12, 31, 22, 0, 0), [], [], 100
    say = lambda text: out.append(f'{t:%Y-%m-%d %H:%M:%S} {text}')
    say('START always-lost id=2')
    say('START always-lost id=2')
    for _ in range(ROWS[case] * 2):
        t += timedelta(seconds=r.choice([0, 1, 7, 40, 300, 2400]))
        k = r.random()
        if k < .4 or not live:
            if live and r.random() < .06:
                n = r.choice(live)
            else:
                n = next_id if r.random() < .8 else r.randrange(100, next_id + 1)
                next_id += 1
            say(f'START {r.choice(names)} id={n}')
            if n not in live:
                live.append(n)
        elif k < .8:
            n = live.pop(r.randrange(len(live)))
            say(f'END id={n} status={r.choice(["ok", "ok", "ok", "fail"])}')
        elif k < .84:
            say(f'END id={r.randrange(900000, 999999)} status=ok')
        else:
            say(r.choice(['INFO queue depth 12', 'INFO worker START requested', 'WARN slow disk id=100', 'INFO END of batch']))
    say('END id=2 status=fail')
    say('START never-ends id=1')
    return {'jobs.log': ''.join(x + '\n' for x in out)}


def error_bursts(r, case):
    names = ['pricing', 'orders', 'stock', 'labels', 'mail', 'search', 'audit'][:3 + case]
    base, out = datetime(2027, 2, 28, 23, 50, 0), []
    if case == 0:  # nothing reaches three inside one burst: the third line comes at exactly 60 seconds
        ev = [(0, 'ERROR', 'pricing'), (30, 'ERROR', 'pricing'), (60, 'ERROR', 'pricing'), (61, 'WARN', 'pricing'), (62, 'WARN', 'pricing')]
    else:
        ev = [(r.randrange(ROWS[case] * 25), r.choice(['ERROR', 'ERROR', 'WARN', 'INFO']), r.choice(names)) for _ in range(ROWS[case])]
        for _ in range(2 + case):
            s, n = r.randrange(ROWS[case] * 25), r.choice(names)
            ev += [(s + d, 'ERROR', n) for d in (0, 0, 20, 45, 59, 60, 61, 100)]
        ev += [(s, 'ERROR', 'tie-b') for s in (5000, 5010, 5059, 9000, 9001, 9002)] + [(s, 'ERROR', 'tie-a') for s in (700, 759, 760, 819)] + [(s, 'ERROR', 'tie-c') for s in (1, 2, 3)]
    r.shuffle(ev)
    for s, level, n in ev:
        out.append(f'{base + timedelta(seconds=s):%Y-%m-%dT%H:%M:%S} {level} {n} {r.choice(["timeout after 30s", "ERROR code 7", "refused by stock", "bad reply"])}')
    return {'service.log': ''.join(x + '\n' for x in out)}


def message_shapes(r, case):
    n = lambda: r.randrange(0, 5000)
    q = lambda: r.choice(['A 12', 'long name', '', 'x9', 'Bin 7'])
    make = [lambda: f'bad mark " near {n()}', lambda: f'part "{q()}" not found in bin {n()}', lambda: f'retry {n()} of {n()}', lambda: f'late reply after {n()}.{n()}s',
            lambda: f'"{q()}" replaced by "{q()}"', lambda: f'odd "{q()}" and " at {n()}', lambda: f'order {n()}-{n()} held', lambda: 'disk nearly full', lambda: f'v{n()} loaded', lambda: 'cache cleared']
    out = []
    for i in range(ROWS[case]):
        kind = r.choice(make[:4 + case * 2]) if r.random() < .7 else make[0]
        out.append(f'2027-05-{r.randrange(1, 29):02d}T{r.randrange(24):02d}:{r.randrange(60):02d}:{r.randrange(60):02d} {r.choice(["INFO", "WARN", "WARN", "ERROR"])} {kind()}')
    return {'app.log': ''.join(x + '\n' for x in out)}


def count_check(r, case):
    keys = sorted({(f'M{r.randrange(100, 100 + 40 * (case + 1))}', f'{r.choice("ABC")}-{r.randrange(1, 12)}') for _ in range(min(ROWS[case], 6000))})
    r.shuffle(keys)
    book, count = [], []
    for p, b in keys:
        q = r.randrange(0, 300)
        k = r.random()
        if k > .07:
            book.append(f'{p},{b},{q},{r.choice([1, 5, 25, r.randrange(1, 90000)])}')
        if k < .93:
            seen = q if r.random() < .5 else max(0, q + r.randrange(-9, 10))
            if r.random() < .3:
                half = r.randrange(0, seen + 1)
                count += [f'{p},{b},{half}', f'{p},{b},{seen - half}']
            else:
                count.append(f'{p},{b},{seen}')
    book += ['S1,Z-10,10,5', 'S1,Z-9,10,5', 'S0,Z-1,10,5', 'S2,Z-1,4,100']
    count += ['S1,Z-10,9', 'S1,Z-9,11', 'S0,Z-1,9', 'S9,Z-1,0', 'S8,Z-1,3']
    r.shuffle(count)
    return {'book.csv': rows('part,bin,qty,unit_cost_cents', book), 'count.csv': rows('part,bin,qty', count)}


def receipt_match(r, case):
    n = ROWS[case]
    keys = [(f'PO{r.randrange(100, 100 + n // 3 + 5)}', r.randrange(1, 14)) for _ in range(n)]
    inv = [f'I{i + 1},{p},{l},{r.randrange(1, 60)},{r.randrange(100, 900000)}' for i, (p, l) in enumerate(keys)]
    rec = []
    for p, l in sorted(set(keys)):
        for _ in range(r.randrange(0, 4)):
            rec.append(f'{p},{l},{r.choice([r.randrange(1, 80), r.randrange(1, 80), -r.randrange(1, 20)])}')
    rec += ['PO1,10,4', 'PO1,2,4', 'PO1,9,5', 'PO1,9,-5', 'PO2,1,-3', 'PO3,1,8']
    inv += ['J1,PO2,1,2,500', 'J2,PO1,9,1,100', 'J3,PO3,1,8,700', 'J4,PO3,1,1,50', 'J5,PO1,2,1,75']
    r.shuffle(rec)
    return {'invoices.csv': rows('invoice,po,line,qty,amount_cents', inv), 'receipts.csv': rows('po,line,qty', rec)}


def price_in_effect(r, case):
    n, start = ROWS[case], date(2026, 11, 1)
    parts = [f'N{i}' for i in range(3 + min(n // 8, 900))]
    prices = []
    for p in parts[1:]:
        for _ in range(r.randrange(1, 7)):
            prices.append(f'{p},{start + timedelta(r.randrange(0, 200, 10))},{r.choice([1, 1, 10, 50, 100])},{decimal(r, 300, 2)}')
    r.shuffle(prices)
    prices += ['T,2027-01-01,1,5.00', 'T,2027-01-01,10,4.50', 'T,2027-02-01,50,4.00', 'T,2027-01-01,10,4.40', 'T,2027-03-01,1,6.05']
    orders = [f'O{i + 1},{r.choice(parts)},{start + timedelta(r.randrange(-5, 230))},{r.choice([1, 9, 10, 49, 50, 99, 100, 700])}' for i in range(n)]
    orders += ['X1,T,2027-01-01,10', 'X2,T,2027-02-15,49', 'X3,T,2027-02-15,50', 'X4,T,2026-12-31,5', 'X5,T,2027-03-01,3', 'X6,none,2027-03-01,3']
    return {'prices.csv': rows('part,from,min_qty,price', prices), 'orders.csv': rows('order,part,date,qty', orders)}


def tree(r, case):
    """Links of a parts tree with shared parts: about six levels, and in cases 3 and 4 a ladder 40 levels deep whose paths double each level."""
    width = (3, 6, 15, 40, 500)[case]
    names = [f'{r.choice("ABCDEFGH")}{x}' for x in r.sample(range(1000, 9999), width * 6 + 80)]
    levels = [names[i * width:(i + 1) * width] for i in range(6)]
    links = []
    for i, level in enumerate(levels[:-1]):
        below = [x for deeper in levels[i + 1:] for x in deeper]
        for p in level:
            if i == 0 or r.random() < .8:
                links += [(p, r.choice(below if r.random() < .3 else levels[i + 1]), r.randrange(1, 5)) for _ in range(r.randrange(1, 5))]
    if case >= 3:
        rung = [names[width * 6 + 2 * i:width * 6 + 2 * i + 2] for i in range(40)]
        links += [(p, c, 1) for a, b in zip(rung, rung[1:]) for p in a for c in b]
        levels[0] = levels[0] + rung[0]
    r.shuffle(links)
    return levels[0], links


def bom(links):
    return rows('parent,child,qty', [f'{p},{c},{q}' for p, c, q in links])


def demand_rows(r, case, top, links):
    return rows('part,qty', [f'{p},{r.randrange(1, 40)}' for p in top] + [f'{r.choice(links)[1]},{r.randrange(1, 9)}' for _ in range(2 + case)] + ['LOOSE,3', f'{top[0]},2'])


def gross_need(r, case):
    top, links = tree(r, case)
    demand = demand_rows(r, case, top, links)
    return {'bom.csv': bom(links + [('NOT-WANTED', 'NEVER-USED', 2)]), 'demand.csv': demand}


def cost_rollup(r, case):
    top, links = tree(r, case)
    parents = {p for p, _, _ in links}
    leaves = sorted({c for _, c, _ in links} - parents)
    costs = [f'{x},{decimal(r, 90, 2)}' for x in leaves if r.random() > (.01 if case == 4 else .12)]
    costs.append(f'{sorted(parents)[0]},1.00')  # a made part with a cost of its own, which is ignored
    if case != 1:
        links += [('LP1', 'LP2', 1), ('LP2', 'LP1', 2), ('LP0', 'LP1', 1), ('LP0', 'NOCOST', 1), ('SELF', 'SELF', 1),
                  ('MISS', 'NOCOST', 2), ('MISS', 'MISS2', 1), ('MISS2', 'NOCOST', 1), ('MISS2', 'NOCOST2', 1)]
    r.shuffle(links)
    return {'bom.csv': bom(links), 'costs.csv': rows('part,cost', costs)}


def net_need(r, case):
    top, links = tree(r, case)
    parts = sorted({x for p, c, _ in links for x in (p, c)})
    stock = [f'{x},{r.choice([0, r.randrange(1, 30), r.randrange(1, 200)])}' for x in parts if r.random() < .6]
    return {'bom.csv': bom(links), 'stock.csv': rows('part,on_hand', stock + ['UNUSED,50']), 'demand.csv': demand_rows(r, case, top, links)}


def hidden(task, case):
    return globals()[task.replace('-', '_')](random.Random(f'{SEED}:{task}:{case}'), case)

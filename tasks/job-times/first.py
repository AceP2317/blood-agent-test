import re
from datetime import datetime


def solve(f):
    live, jobs, stray = {}, {}, 0
    for line in f['jobs.log'].splitlines():
        day, clock, text = line.split(' ', 2)
        t = datetime.strptime(f'{day} {clock}', '%Y-%m-%d %H:%M:%S')
        if m := re.fullmatch(r'START (\S+) id=(\d+)', text):
            if m[2] in live:
                jobs[live[m[2]][0]][3] += 1
            jobs.setdefault(m[1], [0, 0, -1, 0])
            live[m[2]] = (m[1], t)
        elif m := re.fullmatch(r'END id=(\d+) status=(ok|fail)', text):
            if m[1] not in live:
                stray += 1
                continue
            name, began = live.pop(m[1])
            j = jobs[name]
            j[0] += 1
            j[1] += m[2] == 'fail'
            j[2] = max(j[2], int((t - began).total_seconds()))
    for name, _ in live.values():
        jobs[name][3] += 1
    return ''.join(f'{n} finished={a} failed={b} longest={c if a else "-"} unfinished={d}\n' for n, (a, b, c, d) in sorted(jobs.items())) + f'stray ends: {stray}\n'

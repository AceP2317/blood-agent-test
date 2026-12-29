from datetime import datetime


def solve(f):
    times = {}
    for line in f['service.log'].splitlines():
        at, level, service, _ = line.split(' ', 3)
        if level == 'ERROR':
            times.setdefault(service, []).append(datetime.fromisoformat(at))
    found = []
    for service, ts in times.items():
        ts.sort()
        best, start, i = 0, None, 0
        for j, t in enumerate(ts):
            while (t - ts[i]).total_seconds() >= 60:
                i += 1
            if j - i + 1 > best:
                best, start = j - i + 1, ts[i]
        if best >= 3:
            found.append((-best, service, start.isoformat()))
    return ''.join(f'{s} {-n} {at}\n' for n, s, at in sorted(found)) or 'no bursts\n'

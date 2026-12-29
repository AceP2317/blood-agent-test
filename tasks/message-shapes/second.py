def shape(text):
    pieces = text.split('"')
    # An even number of pieces means an odd number of quotes, so the last quote stands alone.
    tail = ['"' + pieces.pop()] if len(pieces) % 2 == 0 else []
    joined = ''.join(p if i % 2 == 0 else '"*"' for i, p in enumerate(pieces)) + ''.join(tail)
    out = []
    for c in joined:
        if '0' <= c <= '9':
            if out[-1:] != ['#d']:
                out.append('#d')
        else:
            out.append(c)
    return ''.join('#' if c == '#d' else c for c in out)


def solve(f):
    counts = {}
    for line in f['app.log'].split('\n')[:-1]:
        level, message = line[20:].split(' ', 1)
        if level in ('WARN', 'ERROR'):
            key = (level, shape(message))
            counts[key] = counts.get(key, 0) + 1
    order = sorted(counts)
    order.sort(key=lambda k: k[1])
    order.sort(key=lambda k: counts[k], reverse=True)
    return ''.join(str(counts[k]).rjust(5) + ' ' + k[0] + ' ' + k[1] + '\n' for k in order[:5])

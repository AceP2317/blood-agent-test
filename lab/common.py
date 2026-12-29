"""The names every part of the lab shares, the way into Ubuntu, and the reader of a task."""
import contextlib
import functools
import hashlib
import importlib.util
import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))).replace('\\', '/')
DISTRO = os.environ.get('LAB_DISTRO', 'Ubuntu-24.04')
RELEASE = '0.0.26'
BLOOD = f'/opt/blood/toolchains/v{RELEASE}'
KINDS = {'table totals': ('open-spend', 'late-days', 'days-of-cover'), 'log scans': ('job-times', 'error-bursts', 'message-shapes'),
         'record matching': ('count-check', 'receipt-match', 'price-in-effect'), 'parts trees': ('gross-need', 'cost-rollup', 'net-need')}
TASKS = [t for ts in KINDS.values() for t in ts]
WAYS = {'guide': 'Blood with the maker\'s instructions', 'bare': 'Blood with only the compiler\'s messages', 'rust': 'Rust'}
LANG = {'guide': 'blood', 'bare': 'blood', 'rust': 'rust'}
MODELS = {'opus': 'claude-opus-5-6', 'haiku': 'claude-haiku-5-5'}
NAMES = {'opus': 'Opus 5.6', 'haiku': 'Haiku 5.5'}
REPEATS = (1, 2)
SECONDS = 10


def ubuntu(command, **more):
    """Runs a command as root inside Ubuntu: through WSL on Windows, and directly on Linux."""
    prefix = ['wsl', '-d', DISTRO, '-u', 'root', '-e'] if os.name == 'nt' else []
    return subprocess.run(prefix + command, capture_output=True, **more)


@contextlib.contextmanager
def awake():
    """Holds Ubuntu open. It stops when nothing runs in it, and a cold start then costs the next call about 11 seconds."""
    p = subprocess.Popen(['wsl', '-d', DISTRO, '-u', 'root', '-e', 'sleep', '40000'], stdin=subprocess.DEVNULL) if os.name == 'nt' else None
    try:
        yield
    finally:
        if p:
            p.kill()


def there(path):
    """The same path as Ubuntu sees it."""
    path = os.path.abspath(path).replace('\\', '/')
    return f'/mnt/{path[0].lower()}{path[2:]}' if path[1:2] == ':' else path


def box(action, lang, **more):
    p = ubuntu(['python3', there(ROOT + '/lab/box.py')], input=json.dumps(dict(action=action, lang=lang, **more)).encode(), timeout=600)
    if p.returncode or not p.stdout:
        raise RuntimeError('the sandbox did not answer: ' + p.stderr.decode('utf-8', 'replace')[-600:])
    return json.loads(p.stdout)


def text(path):
    with open(path, encoding='utf-8', newline='') as f:
        return f.read()


def load(path, name):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


@functools.lru_cache(None)
def solution(task, which):
    return load(f'{ROOT}/tasks/{task}/{which}.py', f'{task}-{which}').solve


@functools.lru_cache(None)
def cases(task):
    """The hidden cases of a task, each with its input files and its fixed answer."""
    inputs = load(ROOT + '/tasks/inputs.py', 'inputs')
    found = [inputs.hidden(task, i) for i in range(inputs.CASES)]
    return [(files, solution(task, 'first')(files)) for files in found]


def example(task):
    folder = f'{ROOT}/tasks/{task}/example'
    return {n: text(f'{folder}/{n}') for n in sorted(os.listdir(folder))}


def fingerprint(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True).encode()).hexdigest()[:16]


def same(got, want):
    """Exact, but for line ends after the last line."""
    return got.rstrip('\n') == want.rstrip('\n')


def save(path, value):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, 'w', encoding='utf-8', newline='\n') as f:
        f.write(value if isinstance(value, str) else json.dumps(value, indent=1, ensure_ascii=False) + '\n')


for stream in (sys.stdout, sys.stderr):
    stream.reconfigure(encoding='utf-8')

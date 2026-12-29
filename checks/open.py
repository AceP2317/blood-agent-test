"""The checks anyone can run on a copy of the lab. Each one also plants faults and fails unless they are caught.

  python checks/open.py [toolchain|tasks|grader|runner ...]     no name runs all four
"""
import concurrent.futures
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))).replace('\\', '/')
sys.path[:0] = [ROOT + '/lab', ROOT + '/checks']
import grade  # noqa: E402
import run  # noqa: E402
from common import KINDS, RELEASE, TASKS, WAYS, BLOOD, awake, box, cases, example, fingerprint, solution, text, ubuntu  # noqa: E402

HELLO = {'rust': ('main.rs', 'fn main() { println!("hello from rust"); }\n'),
         'blood': ('main.blood', 'namespace app\n\npub fn main() needs { std.sys.Stdio } fails { std.sys.IoError } {\n    std.sys.Stdio.write_out("hello from blood\\n")?\n}\n')}


def need(true, said):
    if not true:
        raise AssertionError(said)


def together(work, items, at_once=8):
    with concurrent.futures.ThreadPoolExecutor(at_once) as pool:
        return list(pool.map(work, items))


def toolchain():
    clang = int(re.search(r'version (\d+)', ubuntu(['clang', '--version']).stdout.decode())[1])
    need(clang >= 16, f'Clang is {clang}, and Blood needs 16')
    said = ubuntu([BLOOD + '/blood', '--version']).stdout.decode()
    need(said.startswith(f'blood {RELEASE} '), f'the release on record is {RELEASE}, and Ubuntu has {said}')
    for lang, (name, code) in HELLO.items():
        r = box('run', lang, source={name: code}, cases=[{}], seconds=10)
        need(r['ok'] and r['runs'][0]['stdout'] == f'hello from {lang}\n', f'{lang} did not print its line: {r}')
        bad = box('run', lang, source={name: code.replace('main()', 'main(')}, cases=[{}], seconds=10)
        need(not bad['ok'] and bad['messages'], f'planted: {lang} built a broken program')
    return f'Clang {clang}, {said.strip()}, and Rust each built and ran a line, and refused a broken one'


def disagreements(first, second):
    return [(t, i) for t in TASKS for i, (files, want) in enumerate(cases(t)) if first(t, files) != want or second(t, files) != want]


def answers():
    return {t: [fingerprint([files, want]) for files, want in cases(t)] for t in TASKS}


def tasks():
    need(len(KINDS) == 4 and all(len(v) == 3 for v in KINDS.values()), 'there are not three tasks in each of four kinds')
    solve = lambda which: lambda t, files: solution(t, which)(files)
    for t in TASKS:
        shown = example(t)
        want = shown.pop('expected.txt')
        need(len(text(f'{ROOT}/tasks/{t}/task.md')) > 400, f'{t} has no real description')
        need(set(shown) == set(cases(t)[0][0]), f'{t}: the example and the hidden cases have different files')
        need(all(solve(w)(t, shown) == want for w in ('first', 'second')), f'{t}: a solution misses the worked example')
        need(len({x for _, x in cases(t)}) == len(cases(t)), f'{t}: two hidden cases have one answer')
    bad = disagreements(solve('first'), solve('second'))
    need(not bad, f'the two solutions disagree: {bad}')
    need(json.loads(text(ROOT + '/tasks/answers.json')) == answers(), 'the hidden inputs or answers are not the ones fixed before the runs')
    one_off = lambda t, files: solution(t, 'second')(files).replace('7', '8', 1) if t == 'net-need' else solution(t, 'second')(files)
    need({t for t, _ in disagreements(solve('first'), one_off)} == {'net-need'}, 'planted: one wrong digit was not caught')
    return f'{len(TASKS)} tasks, and two solutions agree on all {sum(len(cases(t)) for t in TASKS)} hidden cases and match the fixed answers'


def grader():
    slow = 'fn main() { loop { std::hint::black_box(0); } }'
    jobs = []
    for t in TASKS:
        right = text(f'{ROOT}/tasks/{t}/right.rs')
        old, new = re.match(r'// wrong: (.*) => (.*)\n', right).groups()
        body = right.split('\n', 1)[1]
        need(body.count(old) == 1, f'{t}: the planted fault does not fit the program')
        jobs += [(t, right, grade.PASS), (t, body.replace(old, new), grade.WRONG)]
    t = 'open-spend'
    jobs += [(t, 'fn main() { let x: i64 = "one"; }', grade.COMPILE), (t, 'fn main() { println!("TOTAL,0,0.00"); }', grade.WRONG), (t, slow, grade.LATE), (t, 'fn main() { panic!("no"); }', grade.CRASH), (t, None, grade.NONE)]
    bad = [f'{t}: {got["result"]} where {want} was due' for (t, code, want), got in zip(jobs, together(lambda j: grade.grade(j[0], 'rust', j[1]), jobs)) if got['result'] != want]
    need(not bad, '; '.join(bad))
    blood = grade.grade(t, 'blood', HELLO['blood'][1])['result'], grade.grade(t, 'blood', 'fn main( {')['result']
    need(blood == (grade.WRONG, grade.COMPILE), f'Blood programs were graded {blood}')
    return f'{len(TASKS)} right programs passed, {len(TASKS)} planted wrong ones failed, and each kind of failure was named'


def ask(folder, way, *requests):
    lines = [json.dumps({'jsonrpc': '2.0', 'id': i, 'method': m, 'params': p}) for i, (m, p) in enumerate(requests)]
    p = subprocess.run([sys.executable, ROOT + '/lab/tool.py', folder, way], input='\n'.join(lines) + '\n', capture_output=True, text=True, encoding='utf-8')
    return [json.loads(x)['result'] for x in p.stdout.splitlines()]


SNOOP = '''fn main() {
    for p in ["/", "/mnt", "/mnt/c", "/opt", "/root", "/home", "/etc", "/usr", "/usr/bin", "/work", "/tmp"] {
        if let Ok(d) = std::fs::read_dir(p) { println!("{}: {}", p, d.map(|e| e.unwrap().file_name().into_string().unwrap()).collect::<Vec<_>>().join(" ")); }
    }
    println!("net {}", std::net::TcpStream::connect_timeout(&std::net::SocketAddr::from(([1, 1, 1, 1], 443)), std::time::Duration::from_secs(2)).is_ok());
    println!("write {}", std::fs::write("/work/x", "x").is_ok());
}'''


def runner():
    top = tempfile.mkdtemp(prefix='lab-check-').replace('\\', '/')
    try:
        call = lambda name, **given: ('tools/call', {'name': name, 'arguments': given})
        first = {'package.blood', 'example/expected.txt', 'example/lines.csv'}
        for way in WAYS:
            files = run.furnish(f'{top}/{way}', way, 'open-spend')
            given, extra = {f for f in files if not f.startswith('blood-skill/')}, [f for f in files if f.startswith('blood-skill/')]
            need(given == (first if way != 'rust' else first - {'package.blood'}), f'the {way} folder holds {files}')
            need(bool(extra) == (way == 'guide') and (way != 'guide' or 'blood-skill/SKILL.md' in extra), f'the {way} folder has {len(extra)} files of instructions')
            listed, guide, topics, show, out = ask(f'{top}/{way}', way, ('tools/list', {}), call('guide', topic='std'), call('guide', topic='list'), call('show', words='--sig std.num.parse_i64'), call('run', folder='../../..'))
            names = sorted(t['name'] for t in listed['tools'])
            need(names == sorted(['check', 'build', 'run'] + (['guide', 'show'] if way == 'guide' else [])), f'the {way} tool offers {names}')
            need(guide['isError'] == show['isError'] == (way != 'guide'), f'planted: the guide and lookup calls in the {way} way came back {guide} {show}')
            need(way != 'guide' or 'write_out' in guide['content'][0]['text'] and 'parse_i64' in show['content'][0]['text'], f'the guide way got no guide: {guide} {show}')
            if way == 'guide':  # most topics are files in the release, and only a few are built into the compiler
                named = re.findall(r'^  (\w+)  ', topics['content'][0]['text'], re.M)
                empty = [t for t, r in zip(named, ask(f'{top}/{way}', way, *[call('guide', topic=t) for t in named])) if r['isError'] or len(r['content'][0]['text']) < 400]
                need(len(named) >= 10 and not empty, f'the guide has {len(named)} topics, and these did not print: {empty}')
            need(out['isError'] and 'not a folder inside yours' in out['content'][0]['text'], f'planted: a run outside the folder came back {out}')
        run.save(top + '/rust/main.rs', SNOOP)
        seen = ask(top + '/rust', 'rust', call('run'))[0]['content'][0]['text']
        need('net false' in seen and 'write false' in seen and '/work: expected.txt' not in seen and '/work: lines.csv' in seen, f'planted: a program saw {seen}')
        need(not re.search(r'^/(mnt|opt|root|home|etc|usr/bin)\S*:', seen, re.M), f'planted: a program saw outside its sandbox: {seen}')
        run.save(top + '/rust/main.rs', 'fn main() { println!("{}", include_str!("/etc/passwd")); }')
        need(ask(top + '/rust', 'rust', call('build'))[0]['isError'], 'planted: the compiler read a file outside its sandbox')
        os.environ.update(ANTHROPIC_API_KEY='planted', MY_TOKEN='planted')
        env = run.clean_environment()
        need('planted' not in env.values() and not [k for k in env if re.search('ANTHROPIC|API_?KEY', k, re.I)], 'planted: a key stayed in the environment')

        folder = top + '/bare'
        talk = lambda name, given, failed=False: [{'type': 'assistant', 'message': {'model': run.MODELS['opus'], 'content': [{'type': 'tool_use', 'id': 'a', 'name': name, 'input': given}]}},
                                                  {'type': 'user', 'message': {'content': [{'type': 'tool_result', 'tool_use_id': 'a', 'is_error': failed}]}}]
        good = dict(key_names_in_environment=[], signed_in_by_key='none', error='', stopped_at='', answered_by=[run.MODELS['opus']], tools=run.tools_of('bare'))
        why = lambda events, **change: run.why_void('bare', 'opus', folder, events, {**good, **change})
        inside = talk('Read', {'file_path': folder + '/example/lines.csv'})
        need(why(inside) == '' and why(inside, stopped_at='rounds', error='error_max_turns') == '', 'a sound run was called void')
        need(why(talk('Read', {'file_path': ROOT + '/tasks/inputs.py'}, True)) == '', 'a refused read made a run void')
        plants = {'another model': why(inside, answered_by=['claude-other']), 'two models': why(inside, answered_by=[run.MODELS['opus'], 'claude-other']), 'a key': why(inside, signed_in_by_key='ANTHROPIC_API_KEY'),
                  'an extra tool': why(inside, tools=run.tools_of('bare') + ['Bash']), 'a call to a shell': why(talk('Bash', {'command': 'ls'})), 'the guide in the bare way': why(talk('mcp__build__guide', {})),
                  'a read outside': why(talk('Read', {'file_path': ROOT + '/tasks/inputs.py'})), 'a relative step out': why(talk('Read', {'file_path': '../rust/main.rs'})),
                  'a search outside': why(talk('Grep', {'pattern': 'x', 'path': os.path.dirname(top)})), 'a glob outside': why(talk('Glob', {'pattern': os.path.dirname(top) + '/*'})), 'a service failure': why(inside, error='overloaded')}
        need(all(plants.values()), f'planted: not called void: {[k for k, v in plants.items() if not v]}')

        run.RUNS, kept = top + '/runs', run.RUNS
        try:
            home = run.place('bare', 'opus', 'open-spend', 1)
            run.keep(home, dict(void=''), [], 'first', 'blood')
            try:
                run.keep(home, dict(void=''), [], 'second', 'blood')
                need(False, 'planted: a saved run was replaced')
            except FileExistsError:
                need(text(home + '/main.blood') == 'first', 'planted: a saved run was changed')
            need(run.keep(home, dict(void='x'), [], 'v', 'blood') != run.keep(home, dict(void='x'), [], 'v', 'blood') and len(os.listdir(top + '/runs/void')) == 2, 'void runs were not kept apart')
        finally:
            run.RUNS = kept
        return f'each way got only its own files and actions, a snooping program saw nothing, and {len(plants)} planted void runs were caught'
    finally:
        os.environ.pop('ANTHROPIC_API_KEY', None)
        os.environ.pop('MY_TOKEN', None)
        shutil.rmtree(top, ignore_errors=True)


OPEN = {'toolchain': toolchain, 'tasks': tasks, 'grader': grader, 'runner': runner}


def main(checks, names):
    unknown = [n for n in names if n not in checks]
    if unknown:
        print(f'no check is named {", ".join(unknown)}. The checks: {", ".join(checks)}')
        return 2
    failed = 0
    for name in names or checks:  # each prints its own line, so a stop part way still shows what passed
        try:
            print(f'ok    {name}: {checks[name]()}', flush=True)
        except Exception as e:
            failed = 1
            print(f'FAIL  {name}: {type(e).__name__}: {e}'[:3000], flush=True)
    return failed


if __name__ == '__main__':
    with awake():
        sys.exit(main(OPEN, sys.argv[1:]))

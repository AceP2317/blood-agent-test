"""Gives one agent one task in a clean folder, lets it work, then grades what it left and saves the whole record.

  python lab/run.py <guide|bare|rust> <opus|haiku> <task> <repeat>     one run
  python lab/run.py batch [ways] [models] [tasks] [repeats] [at once]  every run of those lists that is not saved yet

A list is names with commas between them, or the word all. The agent is Claude Code with no screen, on the plan you are signed in to.
"""
import concurrent.futures
import json
import os
import re
import secrets
import shutil
import subprocess
import sys
import threading
import time
from datetime import datetime

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import grade  # noqa: E402
import tool  # noqa: E402
from common import BLOOD, LANG, MODELS, RELEASE, REPEATS, ROOT, SECONDS, TASKS, WAYS, awake, example, fingerprint, save, text, ubuntu  # noqa: E402

# The pilot ran at 60 rounds. No pilot run reached that, but the longest used 40, so every later run gets 100.
ROUNDS, LIMIT, EFFORT = 100, 900, 'high'
RUNS = ROOT + '/runs'
WHERE = 'C:/Users/Public' if os.name == 'nt' else '/tmp'
FILE_TOOLS = ('Read', 'Glob', 'Grep', 'Write', 'Edit')
KEY_LIKE = re.compile(r'ANTHROPIC|CLAUDE|API_?KEY|TOKEN|SECRET|PASSWORD', re.I)
SYSTEM = ('You are a programmer. You work alone in a folder, using the tools you are given. Nobody can answer questions while you work. '
          'Write the program, test it, and stop when it is finished.')
RULES = '''
## How to hand it in

- Write the program in {name}, in the single file `{file}` in this folder.
- It takes no arguments. It opens the input files by name in the folder it is run in, prints its output to standard output, and exits with status 0.
- Use only the language's standard library. There is no network.
- The folder `example` holds a small worked example: the input files, and the right output in `expected.txt`.
- You have no shell. The build tool has `check`, `build` and `run`. `run` compiles the program, runs it in `example`, and compares the output. You can also make folders of your own with other input files and run it there.
- When you stop, your program is compiled from clean and run on other inputs, some with 20,000 rows. It passes only if every output is exactly right and each run ends within {seconds} seconds. Nothing but the program is graded.
'''
READY = 'The file `package.blood` is ready, names `app.main` as the entry, and cannot be changed. The first line of `main.blood` must be `namespace app`.'
ABOUT = {
    'guide': 'Blood is a new programming language, first released in December 2026, so you have probably never seen it. The folder `blood-skill` holds its makers\' own instructions for coding agents. Start with `blood-skill/SKILL.md`. '
             'The build tool also has `guide`, which prints the language guide, and `show`, which looks up names. ' + READY,
    'bare': 'Blood is a new programming language, first released in December 2026, so you have probably never seen it. There is no documentation here. What the compiler tells you is your only source on the language. ' + READY,
    'rust': 'The compiler is Rust 1.75, and the program is built as edition 2021.'}
now = lambda: datetime.now().astimezone().strftime('%Y-%m-%d %H:%M:%S %z')
told = threading.Lock()


def stamp():
    """Which saved version of the lab made the run. The mark + at its end means files have changed since."""
    if os.path.exists(ROOT + '/lab/house.py'):
        import house
        return house.stamp(ROOT)
    return subprocess.run(['git', 'describe', '--always', '--dirty=+'], cwd=ROOT, capture_output=True, text=True, encoding='utf-8', check=True).stdout.strip()


def skill():
    """The maker's instructions, copied once out of the pinned release and never changed."""
    home = f'{ROOT}/.cache/blood-skill-{RELEASE}'
    if not os.path.exists(home):
        os.makedirs(home + '.part', exist_ok=True)
        packed = ubuntu(['tar', '-C', BLOOD + '/share/skill', '-cf', '-', '.'], check=True).stdout
        subprocess.run(['tar', '-xf', '-', '-C', home + '.part'], input=packed, check=True)
        os.rename(home + '.part', home)
    return home


def prompt(way, task):
    lang = LANG[way]
    rules = RULES.format(name=lang.capitalize(), file='main.rs' if lang == 'rust' else 'main.blood', seconds=SECONDS)
    return text(f'{ROOT}/tasks/{task}/task.md') + rules + '\n' + ABOUT[way] + '\n'


def furnish(folder, way, task):
    """Puts in the agent's folder what its way allows, and nothing else."""
    os.makedirs(folder)
    for name, body in example(task).items():
        save(f'{folder}/example/{name}', body)
    if LANG[way] == 'blood':
        save(folder + '/package.blood', load_package())
    if way == 'guide':
        shutil.copytree(skill(), folder + '/blood-skill')
    return sorted(os.path.relpath(os.path.join(d, f), folder).replace('\\', '/') for d, _, fs in os.walk(folder) for f in fs)


def load_package():
    return re.search(r"^PACKAGE = '(.*)'$", text(ROOT + '/lab/box.py'), re.M)[1].replace('\\n', '\n')


def clean_environment():
    env = {k: v for k, v in os.environ.items() if not KEY_LIKE.search(k)}
    env.update(ENABLE_TOOL_SEARCH='false', CLAUDE_CODE_DISABLE_AUTO_MEMORY='1', MCP_TOOL_TIMEOUT='300000')
    return env


def tools_of(way):
    return list(FILE_TOOLS) + [f'mcp__build__{a}' for a in tool.actions(way)]


def launch(folder, way, model, words, env):
    server = {'mcpServers': {'build': {'command': sys.executable, 'args': [ROOT + '/lab/tool.py', folder, way]}}}
    cmd = [shutil.which('claude.exe') or shutil.which('claude'), '-p', '--restricted', '--setting-sources', '', '--strict-mcp-config', '--mcp-config', json.dumps(server),
           '--settings', json.dumps({'crossSessionInbound': 'refuse', 'advisorModel': 'none'}), '--disable-slash-commands', '--no-session-persistence',
           '--tools', ','.join(FILE_TOOLS), '--allowedTools', ','.join(f'mcp__build__{a}' for a in tool.actions(way)), '--permission-mode', 'acceptEdits',
           '--model', MODELS[model], '--effort', EFFORT, '--max-turns', str(ROUNDS), '--system-prompt', SYSTEM, '--output-format', 'stream-json', '--verbose']
    p = subprocess.Popen(cmd, cwd=folder, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, encoding='utf-8', errors='replace')
    try:
        out, err = p.communicate(words, timeout=LIMIT)
        return out, err, False
    except subprocess.TimeoutExpired:
        if os.name == 'nt':
            subprocess.run(['taskkill', '/PID', str(p.pid), '/T', '/F'], capture_output=True)
        else:
            p.kill()
        out, err = p.communicate()
        return out, err, True


def calls(events):
    """Every tool call in a transcript: its name, its input, and whether it was refused or failed."""
    failed = {c['tool_use_id']: bool(c.get('is_error')) for e in events if e.get('type') == 'user' and isinstance(e['message']['content'], list) for c in e['message']['content'] if c.get('type') == 'tool_result'}
    return [(c['name'], c.get('input') or {}, failed.get(c['id'], True)) for e in events if e.get('type') == 'assistant' for c in e['message']['content'] if c.get('type') == 'tool_use']


def outside(folder, given):
    """The paths a file tool was given that lead out of the agent's folder."""
    top = os.path.realpath(folder).lower() + os.sep
    named = [given[k] for k in ('file_path', 'path') if given.get(k)] + [p for p in [given.get('pattern', '')] if re.match(r'[A-Za-z]:|[\\/~]|\.\.', p) and 'path' not in given and 'output_mode' not in given]
    return [p for p in named if not (os.path.realpath(os.path.join(folder, os.path.expanduser(p))).lower() + os.sep).startswith(top)]


def why_void(way, model, folder, events, record):
    """Why this run cannot count, or an empty string. A run that ends at its turn or time limit counts, as a failure."""
    if record['key_names_in_environment'] or record['signed_in_by_key'] != 'none':
        return 'a key was in reach'
    if record['error'] and not record['stopped_at']:
        return 'the service failed: ' + record['error'][:200]
    if [m for m in record['answered_by'] if m != '<synthetic>'] != [MODELS[model]]:
        return f'answered by {", ".join(record["answered_by"]) or "nobody"}, not {MODELS[model]}'
    if sorted(record['tools'] or []) != sorted(tools_of(way)):
        return 'it was given other tools: ' + ', '.join(sorted(set(record['tools'] or []) ^ set(tools_of(way))))
    for name, given, failed in calls(events):
        if name not in tools_of(way) and not failed:
            return f'it used a tool outside its way: {name}'
        if name in FILE_TOOLS and not failed and outside(folder, given):
            return f'it reached outside its folder: {outside(folder, given)[0]}'
    if 'THE BUILD TOOL ITSELF FAILED' in json.dumps(events):
        return 'the build tool broke'
    return ''


def place(way, model, task, repeat):
    return f'{RUNS}/{way}-{model}-{task}-{repeat}'


def keep(home, record, events, program, lang):
    """Saves a run. One that counts is never replaced, and one that is void goes to its own folder beside the rest."""
    if record['void']:
        k = 1
        while os.path.exists(f'{RUNS}/void/{os.path.basename(home)}-{k}'):
            k += 1
        home = f'{RUNS}/void/{os.path.basename(home)}-{k}'
    if os.path.exists(home):
        raise FileExistsError(f'{home} is saved already, and a saved run is never replaced')
    save(home + '/transcript.jsonl', ''.join(json.dumps(e, ensure_ascii=False) + '\n' for e in events))
    if program is not None:
        save(home + ('/main.rs' if lang == 'rust' else '/main.blood'), program)
    save(home + '/run.json', record)
    return home


def one(way, model, task, repeat, version):
    home, lang = place(way, model, task, repeat), LANG[way]
    if os.path.exists(home):
        return None
    folder = f'{WHERE}/work-{secrets.token_hex(4)}'
    files, env = furnish(folder, way, task), clean_environment()
    began, t = now(), time.time()
    out, err, late = launch(folder, way, model, prompt(way, task), env)
    seconds = round(time.time() - t, 1)
    events = [json.loads(x) for x in out.splitlines() if x.startswith('{')]
    init = next((e for e in events if e.get('type') == 'system' and e.get('subtype') == 'init'), {})
    result = next((e for e in reversed(events) if e.get('type') == 'result'), {})
    program = (tool.source(folder, lang) or {None: None}).popitem()[1]
    used = [name.replace('mcp__build__', '') for name, _, _ in calls(events)]
    record = dict(way=way, model=model, task=task, repeat=repeat, build=version, blood=RELEASE, task_fingerprint=fingerprint([prompt(way, task), example(task)]), files_given=files, began=began, seconds=seconds,
                  answered_by=sorted({e['message']['model'] for e in events if e.get('type') == 'assistant'}), effort=EFFORT, limits=dict(rounds=ROUNDS, seconds=LIMIT), claude_code=init.get('claude_code_version'),
                  tools=init.get('tools'), signed_in_by_key=init.get('apiKeySource'), key_names_in_environment=[k for k in env if re.search(r'ANTHROPIC|API_?KEY|TOKEN|SECRET', k, re.I) and k != 'MCP_TOOL_TIMEOUT'],
                  calls={n: used.count(n) for n in sorted(set(used))}, rounds=len({e['message']['id'] for e in events if e.get('type') == 'assistant'}), list_price_usd=result.get('total_cost_usd'),
                  stopped_at='time' if late else 'rounds' if result.get('subtype') == 'error_max_turns' else '',
                  error=(str(result.get('result') or result.get('subtype')) if result.get('is_error') else '') or ('' if result else err[-400:] or 'no result'))
    record['void'] = why_void(way, model, folder, events, record)
    record['grade'] = {} if record['void'] else grade.grade(task, lang, program)
    keep(home, record, events, program, lang)
    shutil.rmtree(folder, ignore_errors=True)
    with told:
        print(f'{now()[11:19]} {way} {model} {task} {repeat}: {"VOID, " + record["void"] if record["void"] else record["grade"]["result"]} | {len(used)} tool calls, {seconds} s, ${record["list_price_usd"] or 0:.2f}'
              + (f' | stopped at its {record["stopped_at"]} limit' if record['stopped_at'] else '') + (f' | folder still held: {folder}' if os.path.exists(folder) else ''), flush=True)
    return record


def batch(ways, models, tasks, repeats, at_once):
    version = stamp()
    if version.endswith('+'):
        sys.exit('commit first: a run is made from saved code only')
    pick = lambda given, every: list(every) if given == 'all' else given.split(',')
    todo = [(w, m, t, int(r)) for r in pick(repeats, map(str, REPEATS)) for t in pick(tasks, TASKS) for w in pick(ways, WAYS) for m in pick(models, MODELS) if not os.path.exists(place(w, m, t, int(r)))]
    print(f'blood-agent-lab {version}: {len(todo)} runs to make, {at_once} at once', flush=True)
    skill()
    with awake(), concurrent.futures.ThreadPoolExecutor(at_once) as pool:
        made = [r for r in pool.map(lambda x: one(*x, version), todo) if r]
    print(f'made {len(made)}: {sum(bool(r["void"]) for r in made)} void, {sum(r["grade"].get("result") == "passed" for r in made)} passed')
    return made


if __name__ == '__main__':
    if sys.argv[1:2] == ['batch']:
        a = sys.argv[2:] + ['all', 'all', 'all', 'all', '4'][len(sys.argv) - 2:]
        batch(*a[:4], int(a[4]))
    elif len(sys.argv) == 5:
        batch(*sys.argv[1:5], 1)
    else:
        sys.exit(__doc__)

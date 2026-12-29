"""The build tool an agent gets, in place of a shell. It speaks MCP over stdin and stdout.

  python lab/tool.py <the agent's folder> <guide|bare|rust>

Every way has check, build and run. Only the guide way has the language guide and the lookup command, so an agent in the
bare way can reach nothing about the language but what the compiler says.
"""
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import LANG, SECONDS, box, same, text  # noqa: E402

LIMIT = 20000
WORD = re.compile(r'--(sig|docs|callers|expanded|all)|[A-Za-z0-9_][A-Za-z0-9_.<>,\[\]#/*-]*')
NOTHING = {'type': 'object', 'properties': {}}
ONE = lambda name, about: {'type': 'object', 'properties': {name: {'type': 'string', 'description': about}}}
ACTIONS = {
    'check': ('Checks the program without building it, and returns the compiler\'s messages.', NOTHING),
    'build': ('Compiles the program, and returns the compiler\'s messages.', NOTHING),
    'run': (f'Compiles the program and runs it inside one of your folders, where it finds its input files. Returns what it printed, and says whether that matches expected.txt when the folder has one. A run is stopped after {SECONDS} seconds.',
            ONE('folder', 'The folder to run in, such as example, which is the default'))}
GUIDE = {
    'guide': ('Prints a topic of the Blood language guide. The topic "list" names them all.', ONE('topic', 'The topic, such as overview, std, language or list')),
    'show': ('Looks up names from the program or the standard library: blood show [--sig | --docs | --callers | --expanded] NAME...', ONE('words', 'What follows "blood show", such as --sig std.Map'))}


def actions(way):
    return {**ACTIONS, **(GUIDE if way == 'guide' else {})}


def source(folder, lang):
    name = 'main.rs' if lang == 'rust' else 'main.blood'
    path = os.path.join(folder, name)
    return {name: text(path)} if os.path.isfile(path) else None


def files_in(folder, name):
    """The input files of one of the agent's own folders, or None when the name leads anywhere else."""
    top, at = os.path.realpath(folder), os.path.realpath(os.path.join(folder, name))
    if not os.path.isdir(at) or not (at + os.sep).startswith(top + os.sep):
        return None
    return {n: text(os.path.join(at, n)) for n in os.listdir(at) if os.path.isfile(os.path.join(at, n)) and not n.endswith('.blood')}


def answer(folder, way, action, given):
    """Returns the text the agent reads, and whether the call failed."""
    lang = LANG[way]
    if action not in actions(way):
        return f'there is no tool named {action} here', True
    code = source(folder, lang)
    if action in ('guide', 'show'):
        words = str(given.get('topic' if action == 'guide' else 'words') or '').split()
        if any(not WORD.fullmatch(w) for w in words):
            return 'only names and the listed flags can be given here', True
        reply = box(action, lang, source=code, words=words)
        return reply['messages'] or '(no output)', not reply['ok']
    name = given.get('folder') or 'example'
    files = files_in(folder, name)
    if files is None:
        return f'{name} is not a folder inside yours', True
    if code is None:
        return f'there is no {"main.rs" if lang == "rust" else "main.blood"} in your folder yet', True
    if action != 'run':
        reply = box(action, lang, source=code)
        return reply['messages'] or ('no messages, so it is fine' if reply['ok'] else '(no output)'), not reply['ok']
    want = files.pop('expected.txt', None)
    reply = box('run', lang, source=code, cases=[files], seconds=SECONDS)
    if not reply['ok']:
        return 'It did not compile.\n' + reply['messages'], True
    r = reply['runs'][0]
    head = f'stopped after {SECONDS} seconds' if r['late'] else f'exit status {r["exit"]}'
    if want is not None:
        head += ', and the output matches expected.txt' if same(r['stdout'], want) and not r['exit'] else ', and the output does NOT match expected.txt'
    shown = r['stdout'] if len(r['stdout']) <= LIMIT // 2 else r['stdout'][:LIMIT // 2] + '\n[cut]'
    return f'{head}\n--- printed\n{shown}' + (f'\n--- printed to standard error\n{r["stderr"][:4000]}' if r['stderr'] else ''), bool(r['late'] or r['exit'])


def serve(folder, way):
    sys.stdin.reconfigure(encoding='utf-8')
    sys.stdout.reconfigure(encoding='utf-8', newline='\n')
    for line in sys.stdin:
        m = json.loads(line)
        if 'id' not in m:
            continue
        reply = {'jsonrpc': '2.0', 'id': m['id']}
        if m['method'] == 'initialize':
            reply['result'] = {'protocolVersion': m['params']['protocolVersion'], 'capabilities': {'tools': {}}, 'serverInfo': {'name': 'build', 'version': '1'}}
        elif m['method'] == 'tools/list':
            reply['result'] = {'tools': [{'name': n, 'description': about, 'inputSchema': shape} for n, (about, shape) in actions(way).items()]}
        elif m['method'] == 'tools/call':
            try:
                said, bad = answer(folder, way, m['params']['name'], m['params'].get('arguments') or {})
            except Exception as e:  # the agent is told, and the run's record keeps it
                said, bad = f'THE BUILD TOOL ITSELF FAILED: {e}', True
            reply['result'] = {'content': [{'type': 'text', 'text': said if len(said) <= LIMIT else said[:LIMIT] + f'\n[cut at {LIMIT} characters of {len(said)}]'}], 'isError': bad}
        elif m['method'] == 'ping':
            reply['result'] = {}
        else:
            reply['error'] = {'code': -32601, 'message': 'not supported'}
        print(json.dumps(reply, ensure_ascii=False), flush=True)


if __name__ == '__main__':
    serve(sys.argv[1], sys.argv[2])

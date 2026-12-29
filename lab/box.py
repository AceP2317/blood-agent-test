"""Runs inside Ubuntu. Compiles one program in a sandbox, runs it in a second one, and answers in JSON.

Reads one request from stdin: action, lang, and where they apply source, cases, seconds and words.
The compile sandbox holds the compiler and the source. The run sandbox holds the finished program, the C library and one
case's input files. Neither has a network, a home folder or the lab. The release's guide folder is hidden from both,
and only the guide action, which the bare way does not have, can read it.
"""
import json
import os
import resource
import shutil
import subprocess
import sys
import tempfile
import time

BLOOD = os.environ.get('BLOOD_RELEASE', '/opt/blood/toolchains/v0.0.26')
PACKAGE = 'Package {\n    name: "app"\n    version: "0.1.0"\n    entry: "app.main"\n}\n'
BASE = ['bwrap', '--unshare-all', '--die-with-parent', '--new-session', '--clearenv', '--setenv', 'HOME', '/tmp', '--symlink', 'usr/lib', '/lib', '--symlink', 'usr/lib64', '/lib64',
        '--proc', '/proc', '--dev', '/dev', '--tmpfs', '/tmp']
COMPILER = BASE + ['--setenv', 'PATH', '/opt/blood:/usr/bin:/bin', '--setenv', 'BLOOD_TOOLCHAIN', 'local', '--setenv', 'BLOOD_TOOLCHAIN_AUTO', '0', '--setenv', 'BLOOD_CALLS', 'off',
                   '--ro-bind', '/usr', '/usr', '--symlink', 'usr/bin', '/bin', '--ro-bind', BLOOD, '/opt/blood']
PROGRAM = BASE + ['--ro-bind', '/usr/lib', '/usr/lib', '--ro-bind', '/usr/lib64', '/usr/lib64']
COMMANDS = {
    ('check', 'blood'): ['blood', 'check'], ('build', 'blood'): ['blood', 'build', '-o', '/out/program'],
    ('check', 'rust'): ['rustc', '--edition', '2021', '--emit=metadata', '-o', '/tmp/checked', 'main.rs'], ('build', 'rust'): ['rustc', '--edition', '2021', '-C', 'linker=clang', '-O', '-o', '/out/program', 'main.rs'],
    ('guide', 'blood'): ['blood', 'guide'], ('show', 'blood'): ['blood', 'show']}
MOST = 8_000_000


def limits():
    resource.setrlimit(resource.RLIMIT_FSIZE, (400_000_000, 400_000_000))
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))


def go(command, seconds, folder):
    """Runs one sandboxed command. Its output goes to files, so a program that never stops printing cannot fill the memory."""
    out, err, t = os.path.join(folder, 'stdout'), os.path.join(folder, 'stderr'), time.time()
    with open(out, 'wb') as a, open(err, 'wb') as b:
        p = subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=a, stderr=b, preexec_fn=limits, start_new_session=True)
        try:
            code, late = p.wait(seconds), False
        except subprocess.TimeoutExpired:
            p.kill()
            code, late = p.wait(), True
    took = round(time.time() - t, 2)
    text = [open(x, 'rb').read(MOST).decode('utf-8', 'replace') for x in (out, err)]
    return dict(stdout=text[0], stderr=text[1], exit=code, seconds=took, late=late)


def fill(folder, files):
    os.makedirs(folder)
    for name, text in files.items():
        with open(os.path.join(folder, os.path.basename(name)), 'w', encoding='utf-8', newline='') as f:
            f.write(text)
    return folder


def main(ask):
    action, lang = ask['action'], ask['lang']
    top = tempfile.mkdtemp(prefix='box-')
    try:
        source = dict(ask.get('source') or {})
        if lang == 'blood':
            source['package.blood'] = PACKAGE
        work, made = fill(top + '/work', source), fill(top + '/out', {})
        hide = [] if action == 'guide' else ['--tmpfs', '/opt/blood/share']
        compiler = COMPILER + hide + ['--ro-bind', work, '/work', '--bind', made, '/out', '--chdir', '/work', '--']
        first = go(compiler + COMMANDS['build' if action == 'run' else action, lang] + ask.get('words', []), 120, top)
        reply = dict(ok=first['exit'] == 0 and not first['late'], messages=first['stdout'] + first['stderr'] + ('\nstopped after 120 seconds' if first['late'] else ''), compile_seconds=first['seconds'], runs=[])
        if action == 'run' and reply['ok']:
            for i, files in enumerate(ask['cases']):
                case = fill(f'{top}/case{i}', files)
                reply['runs'].append(go(PROGRAM + ['--ro-bind', made, '/out', '--ro-bind', case, '/work', '--chdir', '/work', '--', '/out/program'], ask['seconds'], top))
                if reply['runs'][-1]['late']:
                    break  # it has failed already, and every further case could cost the full limit
        return reply
    finally:
        shutil.rmtree(top, ignore_errors=True)


if __name__ == '__main__':
    sys.stdout.write(json.dumps(main(json.loads(sys.stdin.buffer.read().decode('utf-8')))))

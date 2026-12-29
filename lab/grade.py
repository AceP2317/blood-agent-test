"""Compiles a finished program from clean, runs it on the hidden inputs, and says whether it passed or how it failed.

  python lab/grade.py <task> <program file>
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import SECONDS, box, cases, same, text  # noqa: E402

PASS, NONE, COMPILE, LATE, CRASH, WRONG = 'passed', 'no program', 'would not compile', 'ran too long', 'crashed', 'wrong output'


def grade(task, lang, program):
    """program is the source text, or None when the agent left none."""
    if program is None:
        return dict(result=NONE, cases=[])
    hidden = cases(task)
    reply = box('run', lang, source={'main.rs' if lang == 'rust' else 'main.blood': program}, cases=[files for files, _ in hidden], seconds=SECONDS)
    if not reply['ok']:
        return dict(result=COMPILE, cases=[], messages=reply['messages'][:3000])
    each = [LATE if r['late'] else CRASH if r['exit'] else PASS if same(r['stdout'], want) else WRONG for r, (_, want) in zip(reply['runs'], hidden)]
    return dict(result=next((x for x in each if x != PASS), PASS), cases=each, run_seconds=[r['seconds'] for r in reply['runs']])


if __name__ == '__main__':
    print(grade(sys.argv[1], 'rust' if sys.argv[2].endswith('.rs') else 'blood', text(sys.argv[2])))

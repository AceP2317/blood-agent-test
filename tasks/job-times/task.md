# How long each job ran

Pair the start and end lines in a job log, and sum up each job's runs.

## Input

`jobs.log` holds one entry a line, in time order. Every line starts with a date and a time, `YYYY-MM-DD HH:MM:SS`, then one space. What follows is one of these:

- `START name id=N` means a run of the job `name` began under the number `N`.
- `END id=N status=S` means the run under the number `N` ended. `S` is `ok` or `fail`.
- Anything else is not about a run, and is skipped. Such a line can still hold the words START or END later on, but never as its first word after the time with an `id=` in the place shown above.

How runs pair up:

- An END closes the run that is going under its number. The number can then be used again by a later START, for any job.
- An END whose number has no run going is a stray end.
- When a START uses a number that still has a run going, that earlier run never finished. The new run takes over the number.
- A run still going when the log ends never finished.

## Output

One line for each job name that has a START, in ascending order of name:

`name finished=F failed=X longest=S unfinished=U`

- `F` is the number of runs that ended, whatever their status, and `X` is how many of those ended with `fail`.
- `S` is the length in seconds of the longest run that ended, or `-` when `F` is 0. Runs can pass midnight, a month end or a year end.
- `U` is the number of runs that never finished.

Then one last line: `stray ends: N`

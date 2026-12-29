# Bursts of errors

Find the worst burst of errors for each service in a log.

## Input

`service.log` holds one entry a line: `YYYY-MM-DDTHH:MM:SS LEVEL service message`

- `LEVEL` is `INFO`, `WARN` or `ERROR`. Only `ERROR` entries count. The message can hold any words, `ERROR` among them.
- The entries are not in time order. Several can have the same time.

A burst is a group of `ERROR` entries of one service whose earliest and latest times are less than 60 seconds apart. Two entries exactly 60 seconds apart are never in one burst.

## Output

For each service, find the greatest number of entries that any one burst can hold. Print a line for each service where that number is 3 or more:

`service count start`

- `start` is the time of the earliest entry in that burst, written as in the log. When several bursts hold the greatest number, use the one that starts earliest.
- The greatest count goes first. Services with equal counts go in ascending order of name.

When no service has a burst of 3 or more, print the one line `no bursts`.

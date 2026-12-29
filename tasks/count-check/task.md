# Counted stock against the book

Compare what was counted in each bin with what the book says is there.

## Input

`book.csv` starts with the header `part,bin,qty,unit_cost_cents`. Each part and bin pair appears once.

`count.csv` starts with the header `part,bin,qty`. The same part and bin pair can appear more than once, because a bin can be counted in stages. Add those counts together.

All quantities are whole numbers, 0 or more. `unit_cost_cents` is a whole number of cents.

## Output

One line for each part and bin pair that was counted and whose counted total differs from the book:

`part,bin,book,counted,difference,value`

- `difference` is counted minus book, so it is negative when stock is missing.
- `value` is `difference` times the unit cost, in dollars with exactly two decimal places, such as `-0.05` or `12.50`.
- A counted pair that is not in the book has `book` 0. Its cost is unknown, so its `value` is `?`. When its counted total is 0, it does not differ and is not printed.

The order of the lines:

1. Pairs with a known value first, the greatest absolute value first. Equal absolute values go in ascending order of part, then of bin.
2. Pairs with the value `?` after them, in ascending order of part, then of bin.

Compare parts and bins as plain text, so `Z-10` comes before `Z-9`.

Then two last lines:

- `net V`, where `V` is the sum of all the known values, written the same way.
- `uncounted N`, where `N` is the number of book pairs that do not appear in `count.csv`.

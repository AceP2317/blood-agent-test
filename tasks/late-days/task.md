# Late deliveries by month

Show how many deliveries came late in each month, and how late the worst one was.

## Input

`receipts.csv` starts with the header `receipt,vendor,promised,received`. Every other line is one delivery.

- `promised` and `received` are dates written `YYYY-MM-DD`.
- `received` is empty when the delivery has not come yet. Such a delivery is open.
- A delivery is late when `received` is after `promised`. Its days late are the calendar days between the two dates.

## Output

One line for each month that has a promised date in it, earliest month first. A delivery belongs to the month of its `promised` date.

`YYYY-MM received=R late=L ontime=P worst=W open=O`

- `R` is the number of deliveries that came, `L` is how many of those were late, and `O` is the number still open.
- `P` is the percent of the `R` deliveries that were not late, with exactly one decimal place. Half rounds up, so 6.25 percent prints as `6.3`. When `R` is 0, print `-` for `P`.
- `W` is the greatest days late in that month, or 0 when none was late.

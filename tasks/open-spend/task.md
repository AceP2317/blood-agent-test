# Open spend by vendor

Add up the value of the open purchase order lines for each vendor.

## Input

`lines.csv` starts with the header `po,line,vendor,qty,unit_price,status`. Every other line is one purchase order line.

- A field may have spaces before or after it. They are not part of the field.
- Blank lines can appear anywhere and are skipped.
- `qty` is a whole number. `unit_price` is a number with zero to four decimal places, such as `7`, `7.5` or `7.1255`.
- `status` is `open`, `closed` or `canceled`. Only `open` lines count.

## Output

One line for each vendor that has an open line: `vendor,lines,total`

- `lines` is the number of open lines.
- `total` is the sum of `qty` times `unit_price`, with exactly two decimal places. Add the exact values first, then round the sum once. Half a cent rounds up.
- Put the greatest exact total first. Vendors with equal exact totals go in ascending order of vendor.

Then one last line: `TOTAL,lines,total` for all open lines together. Its total is also rounded once, from the exact sum. When there are no open lines, the whole output is `TOTAL,0,0.00`.

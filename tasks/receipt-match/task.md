# Invoices against receipts

Check each invoice against the goods that were received, and use up the received quantity as you go.

## Input

`receipts.csv` starts with the header `po,line,qty`. Each row says some goods came in for one purchase order line. The same `po` and `line` can appear many times. A negative `qty` means goods were sent back. The quantity received for an order line is the sum of all its rows.

`invoices.csv` starts with the header `invoice,po,line,qty,amount_cents`. Each row is one invoice for one order line, with `qty` at least 1.

## How to match

Take the invoices in the order of the file. For each one, look at the quantity still left for its `po` and `line`, which is the quantity received less what earlier invoices used.

- When the quantity left is at least the invoice's `qty`, the invoice is `matched`. It uses `qty` of what is left.
- When the quantity left is more than 0 but less than `qty`, the invoice is `short N`, where `N` is the missing quantity. It uses everything that is left.
- When the quantity left is 0 or less, or the order line has no receipts, the invoice is `no receipt`. It uses nothing.

## Output

1. One line for each invoice, in the order of the file: `invoice: status`
2. Then these three lines, each with the number of invoices and the sum of their amounts in dollars with two decimal places. Print a line even when its number is 0:

`matched COUNT AMOUNT`
`short COUNT AMOUNT`
`no receipt COUNT AMOUNT`

3. Then one line for each order line that still has more than 0 left after all the invoices: `left PO LINE QTY`. Put them in ascending order of `po` as plain text, then in ascending order of `line` as a number, so line 9 comes before line 10.

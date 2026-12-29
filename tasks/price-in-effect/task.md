# The price in effect

Price each order from a price list whose prices change by date and by quantity.

## Input

`prices.csv` starts with the header `part,from,min_qty,price`. Each row sets a price for a part, from the date `from` on, for orders of at least `min_qty`.

`orders.csv` starts with the header `order,part,date,qty`.

Dates are written `YYYY-MM-DD`. Quantities are whole numbers. Prices always have exactly two decimal places.

## Which price applies

Look at the price rows for the order's part whose `from` is on or before the order's date and whose `min_qty` is at most the order's `qty`. Among those rows:

1. Take the row with the latest `from`.
2. If several rows have that date, take the one with the greatest `min_qty`.
3. If several rows still remain, take the one that comes last in the file.

If no row is left at the start, the order has no price.

## Output

One line for each order, in the order of the file: `order,part,price,extended`

- `extended` is the price times the order's `qty`, with exactly two decimal places.
- For an order with no price, print `none` for both `price` and `extended`.

Then two last lines:

- `total V`, where `V` is the sum of all the extended amounts, with exactly two decimal places.
- `unpriced N`, where `N` is the number of orders with no price.

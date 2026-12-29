# The most common warnings

Group log messages that differ only in their numbers and quoted names, and print the most common groups.

## Input

`app.log` holds one entry a line: `YYYY-MM-DDTHH:MM:SS LEVEL message`

- `LEVEL` is `INFO`, `WARN` or `ERROR`. Skip the `INFO` entries.
- The message is everything after the space that follows `LEVEL`. It holds plain ASCII text.

Turn each message into its shape in two steps:

1. Read it from left to right. Replace each double quote, the next double quote after it, and everything between them with `"*"`. A double quote that has no other after it stays as it is.
2. Then replace every unbroken run of the digits 0 to 9 with one `#`.

So `part "A 12" not found in bin 7` becomes `part "*" not found in bin #`.

## Output

Count the entries for each pair of level and shape. Print the five pairs with the greatest counts, or all of them when there are fewer than five:

`count LEVEL shape`

- `count` is padded with spaces on the left to a width of 5 characters.
- The greatest count goes first. Equal counts go in ascending order of shape, compared byte by byte, and then in ascending order of level.

When there is nothing to print, the output is empty.

# Parts about to run out

List the parts whose stock lasts less than 10 days.

## Input

`stock.csv` starts with the header `part,description,on_hand,daily_use`. Every other line is one part.

- `description` may be wrapped in double quotes. Inside the quotes, a comma is part of the text, and two double quotes in a row stand for one double quote. So `"plate, 3"" wide"` means `plate, 3" wide`.
- The other three fields are never quoted.
- `on_hand` is a whole number. It can be negative, and a negative number counts as 0.
- `daily_use` is a whole number, 0 or more.

A part's cover is `on_hand` divided by `daily_use`, in days. A part with a `daily_use` of 0 has no cover figure and is never listed.

## Output

One line for each part whose cover is less than 10: `part|description|cover`

- `description` is the plain text, with the wrapping quotes gone and each doubled quote turned into one.
- `cover` has exactly one decimal place and is cut, not rounded, so 9.99 prints as `9.9`.
- The least exact cover goes first. Compare the exact values, not the printed ones. Parts with equal exact cover go in ascending order of part.

Then one last line: `N of M parts under 10 days`. `N` is the number of parts listed, and `M` is the number of parts in the file.

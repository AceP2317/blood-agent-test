# The cost of every made part

Roll the cost of purchased parts up through a parts tree, and say which made parts cannot be costed.

## Input

`bom.csv` starts with the header `parent,child,qty`. Each row says that one `parent` contains `qty` of `child`. A child can itself be a parent, and the same child can sit under many parents. If a parent and child pair appears twice, add the two quantities.

`costs.csv` starts with the header `part,cost`. Each row gives the cost of one part, always with exactly two decimal places.

A made part is a part that is a `parent` at least once. Every other part is a purchased part.

- The cost of a purchased part is its cost in `costs.csv`. It may be missing there.
- The cost of a made part is the sum, over its children, of `qty` times the child's cost. If `costs.csv` has a row for a made part, ignore that row.

The rows of both files are in no special order. The tree can be up to 100 levels deep, and shared parts can make the number of different paths through it far too great to walk one by one. Every cost in cents fits in a signed 64-bit number.

The file can hold mistakes: a part can contain itself, directly or further down.

## Output

One line for each made part, in ascending order of part. It is the first of these that is true:

1. `part loop` when a part that contains itself is found anywhere in its tree, the part itself included.
2. `part incomplete N` when a purchased part with no cost is found anywhere in its tree. `N` is the number of different purchased parts with no cost in its whole tree.
3. `part COST` otherwise, with exactly two decimal places.

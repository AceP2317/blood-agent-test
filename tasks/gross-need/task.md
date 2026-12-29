# What to buy for a build plan

Work out how many of each purchased part a build plan needs, down through every level of the parts tree.

## Input

`bom.csv` starts with the header `parent,child,qty`. Each row says that one `parent` contains `qty` of `child`. A child can itself be a parent, and the same child can sit under many parents. If a parent and child pair appears twice, add the two quantities. No part contains itself at any depth.

`demand.csv` starts with the header `part,qty`. Each row asks for `qty` of a part, at least 1. A part can appear more than once, and then its quantities add up. The part can be at any level of the tree, or in no `bom.csv` row at all.

A purchased part is a part that is never a `parent`.

The rows of both files are in no special order. The tree can be up to 100 levels deep, and shared parts can make the number of different paths through it far too great to walk one by one. Every quantity in the answer fits in a signed 64-bit number.

## Output

One line for each purchased part that the demand needs, in ascending order of part: `part,qty,level`

- `qty` is the total needed for the whole demand, through every path.
- `level` is the greatest number of steps down from any part in `demand.csv` to this part. A part that is only asked for directly has level 0.

Leave out purchased parts that the demand does not reach.

# What to make and buy after using stock

Work out how many of each part must still be made or bought for a build plan, using stock at every level of the parts tree first.

## Input

`bom.csv` starts with the header `parent,child,qty`. Each row says that one `parent` contains `qty` of `child`. A child can itself be a parent, and the same child can sit under many parents. If a parent and child pair appears twice, add the two quantities. No part contains itself at any depth.

`stock.csv` starts with the header `part,on_hand`. Each part appears at most once. A part that is not there has 0 on hand.

`demand.csv` starts with the header `part,qty`. Each row asks for `qty` of a part, at least 1. A part can appear more than once, and then its quantities add up. The part can be at any level of the tree, or in no `bom.csv` row at all.

The rows of all three files are in no special order. The tree can be up to 100 levels deep, and shared parts can make the number of different paths through it far too great to walk one by one. Every quantity in the answer fits in a signed 64-bit number.

## How stock is used

- The gross need of a part is its own demand, plus, for every parent of the part, the parent's net need times `qty`.
- The net need of a part is its gross need less its stock on hand, but never less than 0.

So a part's stock is used once, against the part's whole gross need from every parent together. A parent that is fully covered by stock needs no children.

## Output

One line for each part whose gross need is more than 0, in ascending order of part: `part gross G stock S net N`

- `G` is the gross need and `N` is the net need.
- `S` is the quantity taken from stock, which is `G` minus `N`.

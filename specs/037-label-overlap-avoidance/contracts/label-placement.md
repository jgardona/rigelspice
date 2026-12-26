# Contract: Label Placement

`place(requests, obstacles) -> placements` is a pure function. The same input, in any order of its
lists, gives the same result.

## Free

A label inks one box per line of its text, not the blank beside a short line or above and below
the letters. A candidate is free when what it inks overlaps no obstacle and no placed label (touching edges is allowed),
and, unless it is the first candidate, is not nearer to another symbol than to its own.

Symbol obstacles are what a symbol draws: flat two-terminal parts are lower than their hit boxes.

## Order

1. Fixed requests take their candidate and become obstacles.
2. Requests whose first candidate is free, and does not overlap an earlier one of this step, take it.
3. The others, sorted by owner position (y, x), kind and text, take their first free candidate.
4. Without a free candidate: the one with the least area over other labels, then the least area over
   obstacles, then the earliest.

## Candidates

Each list is repeated 1 and 2 grid units farther out.

| Label | Order |
|-------|-------|
| Component, leads along x | above (today's place), below, right, left, then above and below aligned to each end |
| Component, upright | right (today's place), left, above, below, then right and left aligned to each end |
| Meter name | above the whole meter (today's place), right of the body, left of the body, below, then the four corners |
| Node name | upper right (today's place), upper left, lower right, lower left, right, left, above, below |

The designator and value form one block, laid out as today (lines left aligned).

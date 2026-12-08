# Lab: Measure a keyboard mapping

## Specify the task before comparing layouts

A document reader has four focusable controls: Zoom in, Zoom out, Reset, and Fit. All layouts preserve those labels; only the positions change. Arrow keys move one grid cell and stop at boundaries. The lab assigns costs to going between pairs that a particular workload uses often. Those weights are explicit assumptions, not measurements from people.

## Compare feasible routes, not just distance on paper

Treat each enabled focus movement as an edge. Breadth-first search finds the minimum number of key presses from one control to another. With a fully occupied rectangular grid and no wraparound, the independent answer is the sum of the horizontal and vertical separations. The equivalence breaks if cells are disabled or an arrow jumps across a group.

- [Python model and test](../code/python/mapping.py)
- [Rust model and test](../code/rust/mapping.rs)

Each implementation verifies 48 shortest-path comparisons and scores all 72 label assignments across three grids. In the example workload, every shape can reach the best weighted score of 10. The worst score is 19 for the square and 23 for either line. The square's lower worst-case effort does not make it universally better.

## Check what the metric misses

Try the layouts with keyboard-only participants and ask them to predict where focus moves. Record mistaken moves, recovery steps, and whether the focus ring is visible. A mapping can look good in the path model and still be confusing if people bring different layout conventions. Also assess tab order and text labels; arrow distance cannot represent either one.

See [knowledge and mapping](03.md) and [constraints and feedback](04.md).

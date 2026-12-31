# Design

The board decides which task comes next, because it knows the order and the filter, and both views ask it with one call. The large view only closes when there is none.

Below the last task the way leads back to the top, so that nothing is left behind when the owner began in the middle.

- Rejected: stopping at the lowest task. Tasks above would wait although the owner is still reviewing.
- Rejected: going on after a decision in *Done*. That is a correction of one task, not a queue.

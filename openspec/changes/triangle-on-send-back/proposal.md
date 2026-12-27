# The yellow triangle appears with *Send back*

## Why

After *Send back* the card only shows a pencil. The yellow triangle comes with the hand-over, so until then nothing on the board says that something is wrong with the task and that it was already worked on.

## What changes

The yellow triangle appears the moment a task is sent back, or its last question is answered, and stays until an agent starts it. It means that an agent has already worked on the task, no matter who has it now. The pencil beside it still says that it is not handed over yet.

This replaces the earlier answer of the owner that only tasks back with the agents get the triangle.

## Impact

- Specs: `desktop-app`. The requirement moves here from the change `hand-over`, as it is not in the specs yet.
- Code: `shive-core`, `shive`.

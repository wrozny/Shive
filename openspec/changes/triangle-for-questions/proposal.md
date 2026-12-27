# The red triangle is only for questions

## Why

Every card in *To review* carries a red triangle, also when an agent only reports that a task is done. So the owner cannot see at a glance where an answer is needed, and finished work looks like a problem.

## What changes

A card carries the red triangle only while an agent waits for an answer. Finished tasks in *To review* have no mark, because the column says enough. The mark is now called *Waiting for your answer*.

## Impact

- Specs: `desktop-app`. The requirement moves here from the change `task-options-and-questions`, as it is not in the specs yet.
- Code: `shive-core`, `shive`.

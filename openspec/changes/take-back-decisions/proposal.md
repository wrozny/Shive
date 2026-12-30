# Decisions can be taken back and count once

## Why

In the large view the next task appears in the place of the one just decided. A double click decides about both, and the task that was accepted or sent back by mistake is out of sight.

## What changes

- `Ctrl+Z` takes back the last decision, and the ones before it when pressed again.
- After a decision the buttons wait for one second.

## Impact

- Specs: `desktop-app`

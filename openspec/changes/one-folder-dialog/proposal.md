# One folder dialog at a time

## Why

*Change…* and *Open project…* open the folder dialog of Windows. Nothing ties it to the window of Shive, so every further click opens one more, and a dialog can disappear behind the window.

## What changes

- There is at most one folder dialog, no matter how often and where the owner clicks.
- The dialog belongs to the window: it stays in front of it, and the window waits for the answer.

## Impact

- Specs: `desktop-app`.
- Code: `folders.rs`, `main.rs`.

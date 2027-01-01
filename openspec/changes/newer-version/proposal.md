# The window tells that a newer version was installed

## Why

After an update an open window goes on in the old version and does not say so. A finished task came back because the owner looked for a new shortcut in an old window.

## What changes

- One message, *There is a newer version*, with *Restart Shive*. It stays until it is closed.
- A small sign in the top bar until Shive is restarted. Pressing it restarts as well.
- Restarting saves the text being typed and opens the same project. What was typed for an agent, which is not on the board, is handed on.

## Impact

- Specs: `desktop-app`.
- Not included: looking for updates on the network, restarting by itself, the name typed for a new project.

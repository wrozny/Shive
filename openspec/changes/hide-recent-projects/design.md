# Design

A project has a mark `hidden`, which showing the project clears. Every way of opening one passes `set_shown_project`, so that rule is in one place.

- Rejected: clearing the time of the last use. The project would only move to the end of the list.
- Rejected: bringing a project back when an agent works on it. The owner has just said that it should not be there, and an agent that is still busy would undo that within seconds.

`Store::projects` goes on returning all projects, because agents may address each of them by name. Only the window leaves the hidden ones out.

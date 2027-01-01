# Design

- `install.ps1` renames the running file and puts the new one in its place. The storage thread compares the time of the file at its own path with the time at the start, in the look it takes every second anyway.
- Rejected: looking only when the window gets the focus. The toolkit does not report that, and a window that is in view would stay silent.
- Rejected: watching the folder. Another thread and handle for something that happens once.
- The new process starts after the last write of the old one. What was typed for an agent goes along as an argument. Rejected: a variable, because agents would inherit it; the board, because nothing else needs it there.

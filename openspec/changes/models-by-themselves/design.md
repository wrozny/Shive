# Design

- **Names of levels.** The programs tell only identifiers, and Codex describes them in sentences. The names that differ are a small table in `agents.rs`; any other level begins with a capital letter, so a new one is readable without an update. The board keeps the identifier, because the program wants it back.
- **Which option.** Shive asks `codex exec --help` before it starts a conversation with an effort. Rejected: a limit by version, since nobody tells which version brought the option, and always `--effort`, which an older Codex refuses with an error.
- **When to ask.** The first opening of the dialog in a window asks both programs, or there would be nothing to choose. Every opening of the list asks the chosen one again. Rejected: asking by a timer, which would use the processor while idle.

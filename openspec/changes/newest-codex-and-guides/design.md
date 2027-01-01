# Design

- **Newest copy, by `--version`.** It takes a tenth of a second and is asked only when there are several copies. Rejected: always the copy of the app, because the one on the PATH may be newer. Rejected: joining the models of all copies, because then each model would need its own program.
- **Paths in the prompt, not texts.** An agent reads the skills it needs. Their texts would cost tokens in every conversation. The paths are absolute, because a worktree lacks skills that are not committed.
- A skill that is there for several programs is named once.
- Claude Code with `-p` loads the settings, plugins, skills and instructions of the owner and the project by itself. The record of a delegated conversation showed them.

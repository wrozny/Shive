## ADDED Requirements

### Requirement: Newest copy of a program
Where several copies of Codex are installed, on the PATH or by its desktop app, the newest one SHALL tell the models and do the work. Each window SHALL ask the programs for their models when the dialog is opened first.

#### Scenario: The app is ahead
- **WHEN** the Codex app brings a newer copy than the one on the PATH, and the dialog is opened in a new window
- **THEN** the models of the newer copy are offered without pressing anything, and a delegated task runs in that copy

### Requirement: Guides of the project
The prompt of a delegated agent SHALL name `AGENTS.md` and `CLAUDE.md` as far as they are in the folder of the project, and every skill in `.claude/skills`, `.agents/skills` and `.codex/skills` once, and SHALL ask to follow those that fit.

#### Scenario: Skills of the other program
- **WHEN** a task of a project with skills in `.claude/skills` is delegated to Codex
- **THEN** its prompt names the file of each of them

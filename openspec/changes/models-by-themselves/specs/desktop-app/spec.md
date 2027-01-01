## ADDED Requirements

### Requirement: Models renew themselves
Opening the list of models SHALL show the known models at once, ask the chosen program for its current ones and show them in the open list. Nothing else SHALL have to be pressed. Where a program has not told any models, the dialog SHALL offer to check again.

#### Scenario: New model
- **WHEN** a program has got a new model since the dialog was opened, and the owner opens the list of models
- **THEN** the new model appears in it and can be chosen

### Requirement: Names of efforts
Levels of effort SHALL have the names that the app of their program gives them, in every language of the interface.

#### Scenario: The same level in both programs
- **WHEN** both programs offer the level `xhigh`
- **THEN** it is called *Extra* for Claude Code and *Extra High* for Codex

### Requirement: Effort without a warning
The chosen effort SHALL reach Codex in the form that its version asks for.

#### Scenario: Current Codex
- **WHEN** a task is delegated with an effort to a Codex that knows `--effort`
- **THEN** it is started with that option, and its conversation has no warning about a deprecated key

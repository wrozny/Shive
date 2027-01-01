## ADDED Requirements

### Requirement: Told once
`start_task` SHALL return the task in full. Standing owner notes, the beginning of the digest of its area and the general rules for taking a task SHALL come along only if this conversation has not been told them yet or they have changed since. `brief` SHALL always be complete.

#### Scenario: Three tasks of one area
- **WHEN** an agent starts a second task of an area
- **THEN** the answer holds that task and nothing that the agent was told before

#### Scenario: A note changes
- **WHEN** the owner changes a standing note between two tasks
- **THEN** the next `start_task` tells the changed note

### Requirement: One call for small things
The instructions SHALL ask for `brief` once per conversation before work, and not for adding, reading or correcting a task. `add_tasks` SHALL name the known areas when a task begins a new one.

#### Scenario: Unknown areas
- **WHEN** an agent adds a task to an area that did not exist
- **THEN** the answer points the new area out and lists the known ones

### Requirement: Short search
`search` SHALL show at most ten hits, each in one short line, open tasks first, and the number of those left out.

#### Scenario: Many hits
- **WHEN** 240 tasks contain the words
- **THEN** ten are shown, and the answer says that there are 230 more

### Requirement: Budgets of the usual ways
On a board with a full overview, notes and digests, adding or reading a task SHALL cost one call and under 200 characters, one task under 5 000 characters with `brief`, and three tasks of one area under 5 600. The tool list SHALL stay under 4 800 characters and the instructions under 1 900.

#### Scenario: Three tasks
- **WHEN** an agent calls `brief` and then starts and finishes three tasks of one area
- **THEN** arguments and answers together stay under 5 600 characters

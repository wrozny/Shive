# Agent MCP

## Purpose

How agents read and change the board, with as few tokens and as little memory as possible.

## Requirements

### Requirement: Language
Everything the server defines SHALL be in English. The server SHALL ask agents to write board content in the language of the repository, independent of the conversation, and SHALL return that content unchanged.

#### Scenario: English repository, Polish conversation
- **WHEN** an owner speaks Polish with an agent in a repository documented in English
- **THEN** the instructions of the server tell the agent to write the tasks in English

#### Scenario: Polish repository
- **WHEN** an agent adds a task with a Polish title
- **THEN** `brief` shows that title unchanged between English headings

### Requirement: Handoff through brief
`brief` SHALL give an agent without prior knowledge enough to start working: overview, all owner notes in full, tasks in progress, returned tasks, next tasks, all areas with the first line of their digest, and the first line of every outcome that is not in a digest yet. It SHALL NOT contain task descriptions.

#### Scenario: Handoff
- **WHEN** one agent finishes a task and another one calls `brief`
- **THEN** the second agent sees the first line of the outcome and the next task

#### Scenario: Digests
- **WHEN** an area is requested
- **THEN** `brief` shows the full digest of that area and only its tasks

### Requirement: Claiming
`start_task` SHALL give a task to exactly one agent and return it in full together with the standing owner notes.

#### Scenario: Race
- **WHEN** several agents start the same task at once
- **THEN** one succeeds and the others are told that it is in progress

### Requirement: Correcting the route
Agents SHALL be able to add tasks in order, edit and reorder them, and release a task they cannot finish. Several tasks added in one call SHALL be added completely or not at all.

#### Scenario: Reorder
- **WHEN** an agent puts a queued task before another one
- **THEN** `brief` lists them in the new order

### Requirement: Search
`search` SHALL find tasks in every state whose title, area, description, outcome, files or notes contain all words, ignoring case in every alphabet.

#### Scenario: Polish letters
- **WHEN** the query is `ŁÓDŹ` and a title contains `łódź`
- **THEN** the task is found

### Requirement: Refusals that help
A call that breaks a rule SHALL change nothing and return an error saying why and what to do instead.

#### Scenario: Rules
- **WHEN** an agent starts a finished task
- **THEN** it is told that only the owner can send the task back

### Requirement: Budgets
On a board with 300 tasks the server SHALL use less than 5 MB of private memory, `brief` SHALL stay under 6 000 characters without owner notes and overview, and the tool list under 5 000 characters.

#### Scenario: Large board
- **WHEN** 240 of 300 tasks are finished and `brief` is called
- **THEN** all budgets hold

### Requirement: Protocol
The server SHALL speak MCP over stdio, both the stateless revision 2026-07-28 and older revisions that begin with `initialize`. It SHALL offer the prompts `plan`, `next` and `digest`.

#### Scenario: Older client
- **WHEN** a client opens with `initialize` and version 2025-06-18
- **THEN** the server answers with that version and serves the same tools

## ADDED Requirements

### Requirement: Tasks are a direction
The server SHALL tell every agent in its instructions that a task is a direction and not a specification: to fill its gaps so that the result is good to use, to keep what works, to put neighbouring work on the board, to ask when the direction itself is open, and to check the result by using it. The instructions SHALL stay under 2 000 characters. `start_task` SHALL repeat the core of this in one sentence.

#### Scenario: Agent sent straight to a task
- **WHEN** an agent calls `start_task` without having called `brief`
- **THEN** the answer says that the task is a direction and what to do about gaps and open questions

### Requirement: Context where it is needed
The server SHALL tell agents what belongs into the overview, a digest and a summary, and that a fix needs none of it beyond one line. An outcome that an agent finishes as `routine` SHALL NOT appear in `brief`. An overview written by an agent SHALL be at most 2 000 characters long.

#### Scenario: Routine fix
- **WHEN** an agent finishes a task with `routine`
- **THEN** `brief` does not list its outcome, `get_task` shows it in full

#### Scenario: Overview too long
- **WHEN** an agent writes an overview of 2 001 characters
- **THEN** the call is refused, the old overview stays, and the agent is told to move details into digests

## MODIFIED Requirements

### Requirement: Handoff through brief
`brief` SHALL give an agent without prior knowledge enough to start working: overview, all owner notes in full, tasks in progress, returned tasks, next tasks, all areas with the first line of their digest, and the first line of every outcome that is neither in a digest yet nor routine. It SHALL NOT contain task descriptions.

#### Scenario: Handoff
- **WHEN** one agent finishes a task and another one calls `brief`
- **THEN** the second agent sees the first line of the outcome and the next task

#### Scenario: Digests
- **WHEN** an area is requested
- **THEN** `brief` shows the full digest of that area and only its tasks

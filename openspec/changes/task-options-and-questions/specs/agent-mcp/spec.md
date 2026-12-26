## ADDED Requirements

### Requirement: Asking the owner
`ask_owner` SHALL hand a task with a proposal and questions to the owner. `get_task` and `start_task` SHALL show every question with its answer and SHALL say that a task marked as unsure is to be proposed and not built.

#### Scenario: Unsure task
- **WHEN** an agent starts a task the owner is not sure about, and asks
- **THEN** the task waits for the owner, and after the answer another agent reads question and answer in `start_task`

### Requirement: Remembering
For a task the owner wants remembered, `start_task` and `finish_task` SHALL tell the agent to keep what later agents need. Its outcome SHALL stay in `brief` until a digest covers it, also when it is finished as routine.

#### Scenario: Finished as routine
- **WHEN** an agent finishes such a task with `routine`
- **THEN** `brief` still lists its outcome and the answer names `write_digest`

## MODIFIED Requirements

### Requirement: Handoff through brief
`brief` SHALL give an agent without prior knowledge enough to start working: overview, all owner notes in full, tasks in progress, tasks waiting for an answer of the owner, next tasks in the order of the window with high, low and returned ones marked, all areas with the first line of their digest, and the first line of every outcome that is neither in a digest yet nor routine. It SHALL NOT contain task descriptions. Without other orders agents SHALL be told to take the first of the next tasks.

#### Scenario: Handoff
- **WHEN** one agent finishes a task and another one calls `brief`
- **THEN** the second agent sees the first line of the outcome and the next task

#### Scenario: Digests
- **WHEN** an area is requested
- **THEN** `brief` shows the full digest of that area and only its tasks

#### Scenario: Most important first
- **WHEN** the last task of the queue gets a high priority
- **THEN** it is the first one under *Next*

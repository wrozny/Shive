## ADDED Requirements

### Requirement: Worktree in view
The panel and the large view SHALL show the checkout in which a task was taken up, as text that can be selected: relative to the folder of the project, in full outside of it, and by name when it is the main checkout. While it is unknown they SHALL show nothing.

#### Scenario: Agent names its worktree
- **WHEN** an agent names the worktree of the open task
- **THEN** it appears by itself, also before the task has an outcome, and stays after the task is finished

## ADDED Requirements

### Requirement: Numbers of tasks
Every project SHALL number its tasks from 1 in the order in which they are added, independent of other projects. A number SHALL NOT be given twice in a project. An upgrade SHALL keep the numbers of existing tasks.

#### Scenario: Second project
- **WHEN** one project has 50 tasks and a task is added to a new one
- **THEN** it is #1

#### Scenario: Existing project
- **WHEN** a project whose highest number is 94 is upgraded and gets a task
- **THEN** it is #95, and all others keep their numbers

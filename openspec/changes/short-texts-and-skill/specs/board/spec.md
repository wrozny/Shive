## ADDED Requirements

### Requirement: Skill for agents without Shive
While the tasks are in the project folder, Shive SHALL keep a skill in `.claude/skills/shive/SKILL.md` that contains everything an agent needs to work with the files. Shive SHALL renew its own skill, SHALL leave one of somebody else alone, and SHALL remove its own one with the other files.

#### Scenario: Agent in the cloud
- **WHEN** an agent without the MCP server opens a project with `.shive`
- **THEN** it finds a skill that says when to use it and how to take, finish, ask about and add a task

#### Scenario: Project that begins in the cloud
- **WHEN** an agent makes `.shive/project.md` and a task as the skill says, and the owner opens the folder
- **THEN** Shive shows the project with that task

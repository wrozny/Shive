## ADDED Requirements

### Requirement: Sign of an agent
A card in *In progress* SHALL show whether the conversation of its agent is open or has ended, within two seconds. The open task SHALL name the agent and the time of its last sign. Where nothing is known, nothing SHALL be shown.

#### Scenario: Conversation ends
- **WHEN** the process of an agent ends while its task is in progress
- **THEN** the mark on the card changes by itself

### Requirement: Delegation
The project menu SHALL offer to delegate tasks, one by one, by area or all of them, together with standing notes to stress and words of the owner. Claude Code or Codex SHALL be started in the folder of the project with the chosen model and effort, the instructions of the project and access to the board. The last choice SHALL be remembered. Tasks that wait for an answer, have no title or are with an agent SHALL NOT be offered.

#### Scenario: Two tasks
- **WHEN** the owner chooses two tasks, a model and an effort and presses *Delegate*
- **THEN** the program starts with them, and its prompt names both tasks and the instructions of the project

#### Scenario: The program does not start
- **WHEN** the program cannot be started or ends with an error
- **THEN** a message gives the reason

### Requirement: Available models
The models SHALL be those that the installed programs name, by their full names, the newest of every family first. Asking for them SHALL NOT send a message to a model. A program that is not installed SHALL be named as missing.

#### Scenario: Only one program
- **WHEN** only Codex is installed
- **THEN** its models can be chosen, and Claude Code is shown as not installed

### Requirement: Agents in view
The window SHALL list delegated agents with program, model, effort, tasks, folder and last words, offer to stop those that work, and name other agents that have a task in progress. Once a delegated agent ends, its conversation SHALL be archived and a message SHALL tell how it ended.

#### Scenario: Stopping
- **WHEN** the owner stops a working agent
- **THEN** its process ends, and it is listed as stopped

## ADDED Requirements

### Requirement: Conversation of an agent
The owner SHALL be able to open the conversation of every delegated agent in the list, at work or ended, for Claude Code and Codex. It SHALL show what the agent said as formatted text and every use of a tool as one line, without its result. While the agent works, new parts SHALL appear by themselves within two seconds, and the view SHALL stay at the end unless the owner has scrolled away from it. A long record SHALL NOT block the window.

#### Scenario: Following an agent
- **WHEN** the conversation of a working agent is open and the agent uses a tool and writes
- **THEN** one line for the tool and the text appear at the end without any action

#### Scenario: Reading further up
- **WHEN** the owner has scrolled up and the agent goes on
- **THEN** the lines on the screen stay where they are

#### Scenario: Ended conversation
- **WHEN** an agent has ended and the owner opens its conversation in a new window
- **THEN** all of it can be read

#### Scenario: No record
- **WHEN** nothing was kept of a conversation
- **THEN** the window says so

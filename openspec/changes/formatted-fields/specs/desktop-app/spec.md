## ADDED Requirements

### Requirement: Formatted fields
The description of a task, its notes, the standing notes and the overview SHALL be shown formatted, like the texts of agents, as long as they are not being edited. A click into the text and Tab SHALL show its source in the same place, ready to be edited, and the end of the edit SHALL show the formatted text again. The upper edge of the field SHALL stay in its place. A click on a link SHALL open the link, and dragging SHALL select; neither begins an edit.

#### Scenario: Correcting a formatted description
- **WHEN** the owner clicks a heading of a description, types and saves
- **THEN** what was typed is at the end of that heading in the source, and the description is formatted again

#### Scenario: Giving up
- **WHEN** the owner presses Esc while the source is shown
- **THEN** the formatted text is back as it was

#### Scenario: Link in a description
- **WHEN** the owner clicks a link in a description
- **THEN** the link opens and the description stays formatted

#### Scenario: Changed by an agent during the edit
- **WHEN** an agent changes a text that the owner is editing, and the owner gives up the edit
- **THEN** the field shows what the agent wrote

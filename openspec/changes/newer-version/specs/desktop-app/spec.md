## ADDED Requirements

### Requirement: Newer version
Within two seconds after a newer Shive was installed in the place of the running one, the window SHALL tell it in one message with a button that restarts Shive. From then on until the restart a sign in the top bar SHALL offer the same. Shive SHALL NOT restart by itself. A restart SHALL save the text being typed in a task, a note or the settings, keep the words for an agent, and open the same project.

#### Scenario: Message closed
- **WHEN** the owner closes the message
- **THEN** the sign stays in the top bar

#### Scenario: Restart while typing
- **WHEN** the owner presses the sign while a note is half typed
- **THEN** the old window ends, and the new version shows the same project with the note

#### Scenario: Same version
- **WHEN** the version that runs is installed again
- **THEN** nothing is shown

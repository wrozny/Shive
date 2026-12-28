## ADDED Requirements

### Requirement: Weight of code within a line
Code within a line SHALL be bold in every formatted text, except within a link, which keeps its own look. This SHALL NOT change any other character, also when letters or other formats touch the code.

#### Scenario: Name of a file in a sentence
- **WHEN** a text has a file name marked as code
- **THEN** the name is as heavy as the same name in a heading

#### Scenario: Letters touch the code
- **WHEN** a text has a letter right before or after the code, or bold or italic text around or beside it
- **THEN** no character of the markup is shown, and the text around keeps its format

## ADDED Requirements

### Requirement: Formatted texts
The server SHALL tell agents that the texts on the board are Markdown, that formats serve reading and a short result stays one sentence, and that a summary and a digest begin with a plain sentence. Texts that are returned in full SHALL be returned as they were written. Where only the first line of a text is shown, it SHALL be the first line that has words, without its markup. The parts that the server adds to an answer SHALL begin with headings that cannot be mistaken for those of a text.

#### Scenario: Outcome that begins with a heading
- **WHEN** an agent finishes a task with an outcome whose first line is a heading or has bold text, code or a link
- **THEN** `brief` and `search` show the words of that line only, and `get_task` shows the whole outcome unchanged

#### Scenario: First line without words
- **WHEN** an outcome begins with a rule or a block of code
- **THEN** the first line that has words is shown

#### Scenario: Text with the headings of an answer
- **WHEN** the description of a task contains `## Outcome` or `## Notes`
- **THEN** the parts that the server adds can be told apart from it

## ADDED Requirements

### Requirement: Formatted texts of agents
The window SHALL show the outcome of a task, the digests of areas and the questions of agents as Markdown: headings, bulleted, numbered, nested and ticked lists, tables, quotes, blocks of code, lines, bold, italic, struck through text, code and links. A line break SHALL stay a line break. What the window cannot format SHALL be shown as text, and nothing that was written SHALL be left out. The text SHALL be selectable, and the outcome SHALL be copied as it was written with one click.

#### Scenario: Outcome with every element
- **WHEN** an agent finishes a task with an outcome that has headings, lists, a table, code and links
- **THEN** the panel and the large view show each of them formatted, without the characters of the markup

#### Scenario: Table in the panel
- **WHEN** a table has more columns than the panel has room for
- **THEN** it scrolls sideways, the columns of all its rows line up, and the rest of the panel keeps its width

#### Scenario: Word longer than a line
- **WHEN** an outcome has a path or another word that is longer than a line
- **THEN** it is broken into lines and widens nothing

#### Scenario: Not Markdown
- **WHEN** an outcome has a name like `<area>`, a line that begins with `#28` or an unfinished `**`
- **THEN** these characters are shown as they were written, and the rest is formatted

#### Scenario: Only addresses of the web are links
- **WHEN** a text links to a file or to anything else that is not `http` or `https`
- **THEN** its target is shown as text and nothing can be opened

#### Scenario: Selection while agents work
- **WHEN** the owner has selected a part of an outcome and an agent changes another task
- **THEN** the selection stays

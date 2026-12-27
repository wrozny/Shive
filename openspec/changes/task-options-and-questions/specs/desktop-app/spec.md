## ADDED Requirements

### Requirement: Task options
The panel of a task SHALL offer its priority and the marks *I'm not sure about this* and *Remember this*. Beside each mark a button SHALL explain it, by pointing at it and by pressing it. A card SHALL show a high or low priority. The card menu SHALL offer the priority as well.

#### Scenario: Important task
- **WHEN** the owner chooses *High* for the last card of *To do*
- **THEN** the card moves to the top and is marked, and agents see it first

#### Scenario: Explanation
- **WHEN** the owner presses the button beside *Remember this*
- **THEN** a text says what the mark does

### Requirement: Waiting for the owner
Every card in *To review* and every card with an open question SHALL carry a red triangle.

#### Scenario: Agent asks
- **WHEN** an agent asks a question about a task
- **THEN** its card moves to *To review* and carries the triangle

### Requirement: Answering
The panel SHALL show open questions with their options and a field for an own answer, below the notes with the proposal. One click SHALL answer. Until an agent starts the task the owner SHALL be able to change an answer. *Accept* and *Send back* SHALL NOT be offered while a question is open.

#### Scenario: Choosing an option
- **WHEN** the owner clicks an option of the only question
- **THEN** the task returns to *To do* without the triangle, and the agent it is handed over to reads the answer

#### Scenario: Own answer
- **WHEN** the owner types an answer and presses Ctrl+Enter
- **THEN** it counts like a chosen option

## ADDED Requirements

### Requirement: Task options
The panel of a task SHALL offer its priority and the marks *I'm not sure about this* and *Remember this*. Beside each of them a button SHALL explain it, by pointing at it and by pressing it. A card SHALL show a priority other than the normal one. The card menu SHALL offer the priority as well.

#### Scenario: Important task
- **WHEN** the owner chooses *Urgent* for the last card of *To do*
- **THEN** the card is marked and stays where it is

#### Scenario: Explanation
- **WHEN** the owner presses the button beside *Remember this*
- **THEN** a text says what the mark does

### Requirement: Answering
The panel SHALL show open questions with their options and a field for an own answer, below the notes with the proposal. One click SHALL answer. Until an agent starts the task the owner SHALL be able to change an answer. *Accept* and *Send back* SHALL NOT be offered while a question is open.

#### Scenario: Choosing an option
- **WHEN** the owner clicks an option of the only question
- **THEN** the task returns to *To do* without the triangle, and the agent it is handed over to reads the answer

#### Scenario: Own answer
- **WHEN** the owner types an answer and presses Ctrl+Enter
- **THEN** it counts like a chosen option

# Design

## Where the rules live

In the instructions of the server, which every client receives once per session, so they work in every project without a file in its repository. They stay under 2 000 characters, because clients cut longer ones. `start_task` adds one sentence; the prompts only refer to the rules.

- Rejected: a tool or a document with rules. Agents would have to know that they should read it.
- Rejected: the rules in every answer. They would cost tokens again and again and be skipped like any boilerplate.

## Work that leaves no context

The agent that did the work decides with `routine`, and the outcome counts as covered at once. The outcome itself stays in the task and can be found with `search`.

- Rejected: deriving it from the area, such as `fix`. Areas are named freely, and some fixes do leave a pitfall behind.
- Rejected: asking for a digest after every task. Rewriting a digest costs more than the one line in `brief` until the next one.

## Length of the overview

The limit applies to agents and is checked when they write. What the owner types in the window is never refused, and `brief` never cuts an overview.

# Agents know that their texts are Markdown

## Why

- The window shows outcomes, digests and questions formatted, but nobody tells agents. Some write one long paragraph, others format every sentence.
- Only the first line of an outcome and of a digest gets into `brief`. An agent that begins with a heading or with asterisks passes on the markup instead of the result.
- Texts of agents have headings of their own. `## Outcome` in a description looks exactly like the part that Shive adds itself.

## What changes

- The instructions of the server say that texts on the board are Markdown, when a format helps and when one sentence is enough, and that the first line is a plain sentence.
- Where only the first line is shown, it is shown without its markup. A line without any words, such as a rule or the fence of a block of code, is skipped.
- The parts of an answer that Shive adds begin with `=== Name ===` instead of `## Name`.
- Texts are stored and returned in full as they were written.

## Impact

- Specs: `agent-mcp`.
- Code: `shive-core` (first line), `shive-mcp`. No migration, no new parameter of a tool.
- `pulldown-cmark` becomes a dependency of `shive-core`, and with it of the server.

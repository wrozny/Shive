# Design

## The first line

`shive-core` reads the first line with the parser that the window uses for the whole text. So both agree on what is markup, for example that `2 * 3 * 4` and `**kwargs` are not.

- Rejected: taking out the usual signs by hand. It takes about as many lines as asking the parser, and is wrong for names like `__init__` and for signs inside of code.
- Rejected: storing the first line beside the outcome. It would have to be kept in step, and boards that exist would need a migration.

The state of a card depends on whether there is an outcome, so an outcome never has an empty first line. If it has no words at all, its first line is taken as it is.

A backslash before a full stop is an escape in Markdown and a folder in `C:\Shive\.worktrees`. The window knows the difference already. That decision moves to `shive-core`, where both use it.

## Headings of Shive

Full texts are passed on unchanged, so the difference has to come from the headings that Shive adds. `=== Next ===` is no Markdown, costs one token more than `## Next`, and an agent has no reason to write it.

- Rejected: moving the headings of agents down by some levels. It changes what they wrote, also inside of blocks of code.
- Rejected: tags around every part, such as `<outcome>`. The closing ones cost tokens in every answer and add nothing, because the next part begins there anyway.

The name of the project stays `# Name`. It is always the first line, so there is nothing to mix it up with.

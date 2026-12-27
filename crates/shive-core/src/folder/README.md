# Tasks of this project

The owner plans here and agents do the work. The files belong to Shive, the task board of the owner, which reads your changes when it gets the folder back. If you have the MCP tools of Shive, use them instead of these files.

1. **Read [`project.md`](project.md)** first: what the project is, the rules, and all open tasks in order. Shive keeps its lists, so do not edit them; until it has read the folder again, the `status` in the files of the tasks is newer. `areas/` has a digest of what each part of the project already contains; read the one you work on.
2. **Take a task.** Without other orders the first one under *To do*, `priority: urgent` before the others. Leave out those with `draft: yes`: the owner is still writing them. Set `status: doing`.
3. **Do it.** A task is a direction, not a specification: fill its gaps so that the result is good to use. Notes and answers of the owner are binding.
4. **Finish it.** Set `status: review` and add the outcome, for an agent that will not see your diff: the result in one sentence, then decisions and pitfalls.

A task file:

```markdown
---
status: review
area: ui
---
# Title

What is to be done.

## Outcome <!-- shive -->

The list can be exported as CSV.

## Files <!-- shive -->

- src/export.rs - writing the file

## Note from an agent <!-- shive -->

The old printer is still used by the invoices.
```

- `status` is `todo`, `doing` or `review`. Only the owner accepts a task, so never set `done`.
- The comment `<!-- shive -->` marks the headings that Shive understands. Everything else is yours.
- **Ask** when the direction is open, and always when the task says `unsure: yes`: write your proposal as a note, set `status: review` and add the question. The owner answers there.

  ```markdown
  ## Question <!-- shive -->

  Which format?

  ### Options <!-- shive -->

  - CSV (recommended)
  - XLSX
  ```

- **Add a task** as a new file in `tasks/` with any name without a number, such as `tasks/export-as-xlsx.md`: `status: todo`, one short word as `area`, a title and what is to be done. Shive gives it a number.
- Never change or delete the texts of the owner. Write in the language of the existing tasks.

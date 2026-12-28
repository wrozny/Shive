---
name: shive
description: How to work with Shive, the task board of the owner, when only its files are there, for example in the cloud. Use it before any work in a project with a `.shive` folder, and whenever the owner speaks of Shive, the board or its tasks, also to begin a board in a new project.
---
# Tasks of this project

The owner plans on a board called Shive and agents do the work. The folder `.shive` is that board as files. Shive reads your changes when the owner gets the project back. If you have the MCP tools of Shive, use them instead of the files.

1. **Read `.shive/project.md`** first: what the project is, the rules, and all open tasks in order. Shive keeps its lists, so do not edit them; until it has read the folder again, the `status` in the files of the tasks is newer. `.shive/areas/` has a digest of what each part of the project already contains; read the one you work on.
2. **Take a task** from `.shive/tasks/`. Without other orders the first one under *To do*, `priority: urgent` before the others. Set `status: doing`.
3. **Do it.** A task is a direction, not a specification: fill its gaps so that the result is good to use. Notes and answers of the owner are binding.
4. **Finish it.** Set `status: review` and add the outcome, for an agent that will not see your diff: the result in one sentence, then decisions and pitfalls.
5. **Commit `.shive`** together with your work, or the owner will not see it.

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

- **Add a task** as a new file in `.shive/tasks/` with any name without a number, such as `export-as-xlsx.md`: `status: todo`, one short word as `area`, a title and what is to be done. Shive gives it a number.
- **Write short.** The owner reads all of it: two to five short sentences or points per text, no introductions, nothing twice. Keep what matters: why, what, where, how to tell it is done.
- Never change or delete the texts of the owner. Write in the language of the existing tasks, or in the one the owner speaks with you.
- **No `.shive` yet?** If the owner wants a board, make `.shive/project.md` with `# Name of the project` and a few sentences on what it is, and add the tasks. Shive takes them over when the owner opens the folder.

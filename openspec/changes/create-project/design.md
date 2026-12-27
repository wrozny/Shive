# Design

## Who decides whether a folder may be made

`Store::create_project` in `shive-core`, beside `open_project`. It asks the same question as every other way to a project: which folder identifies it? If that is not the new folder itself, the place belongs to another project, and tasks would silently go there. All of this is settled before anything is made, so a refused project leaves no folder behind.

- Rejected: checking the name while it is typed. It needs the rules of Windows in the interface as well, and the disk would be asked from the thread of the window.

## A reason instead of a text

A refusal is `Error::Folder` with a `FolderProblem` and the text it is about. Agents get it as an English sentence, as before. The window chooses its own words for each problem, because its texts are translated.

- Rejected: English texts of `Error::Rule` in the message, as for *Folder not added* until now. The owner would read half a message in another language.

## When the dialog closes

Only when the project is open. Making a folder runs on the storage thread, which can take seconds on a network drive, so the window tells the dialog that it is done with a counter, like the other signals to dialogs. Until then a second press does nothing.

## The button

Dialogs have no OK button, because everything in them applies at once. Here something new is made and there is nothing it could apply to before, so there is one. `DESIGN.md` names the exception.

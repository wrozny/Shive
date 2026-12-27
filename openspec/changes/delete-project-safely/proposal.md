# Delete a project only on purpose

## Why

*Remove this project from Shive* deletes a project with all its tasks and stands in the project menu between everyday commands. One wrong click is enough. The *x* on the lists, which deletes nothing, does not say so, and the owner took it for the same thing.

## What changes

- The command leaves the project menu. The settings get a red tab *Danger* with all projects and *Delete…* beside each.
- A dialog inside the window asks first. It says that all data of the project in Shive is deleted and that the folder on the disk stays, and names the project. *Confirm* can only be pressed after five seconds.
- The *x* on the lists and its message say that the tasks stay.

The owner decided on the place, the countdown and the text in the questions of the task.

## Impact

- Specs: `desktop-app`.
- Code: `settings.slint`, `dialog.slint`, `projects.slint`, `controls.slint`, `shive-core` for the number of tasks. `DESIGN.md` allows this one confirmation.

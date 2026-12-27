# The owner creates a project in Shive

## Why

Shive opens folders that exist. For a new idea the owner has to leave it, make a folder in the Explorer and come back.

## What changes

- *Create project…* in the project menu and on the start screen opens a dialog with a name and a place. It shows the folder that will be made. Enter creates it.
- The place is the folder in which the last project lies, or *Documents* without any project. *Change…* chooses another one.
- Shive makes the folder and nothing in it: no Git repository and no template. The project is open right afterwards.
- A folder that exists already is opened as it is, and a message says so.
- What cannot become a project is refused with a reason in the language of the owner: a name that Windows forbids, a place that is not there, a place inside another project, a folder of Windows. What was typed stays.

## Impact

- Specs: `desktop-app`.
- Code: rules in `shive-core`, dialog and messages in `shive`.
- A folder that is refused becomes an error of its own in `shive-core`. Until now its English text was shown to the owner as well.

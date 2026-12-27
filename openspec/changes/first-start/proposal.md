# Several first agents at once

## Why

On a computer without a board, agents that start at the same moment may get *database is locked*: SQLite does not wait for other processes while it sets up the journal of a new file.

## What changes

Opening the board waits for the others, as every write does already.

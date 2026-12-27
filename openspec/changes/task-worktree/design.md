# Design

## Who knows the worktree

Only the agent does. A server is started by its client, often in the main checkout although the conversation works in a worktree, so its folder says nothing there. In a linked worktree it does: nobody starts a server there for work elsewhere.

- Rejected: always taking the folder of the server. The owner would read *Main project folder* for work that is somewhere else, which is worse than reading nothing.
- Rejected: asking Git for the worktrees of the repository. It lists them, but not who works in which.

Often the worktree does not exist yet when the task is started, so `update_task` takes it as well, and the answer to `start_task` names that way.

## What is recorded

The top folder of the checkout as a full path, reduced and checked by the core. Agents may name any folder in it. A folder that is missing, relative or part of another project is refused: resolved against the folder of the server it could silently become the main checkout.

The value belongs to the last start. It stays after finishing, sending back, archiving and after the worktree is gone, because it still tells where the work was done. The next start replaces it, also with *unknown*.

The window makes the path relative to the project. The core keeps it whole for agents, who need a path they can use.

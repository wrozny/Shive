## MODIFIED Requirements

### Requirement: Digests cover named tasks
A digest SHALL cover exactly the finished tasks named when it is written, and tasks finished as routine count as covered from the start. A task that is reopened, finished again or moved to another area SHALL no longer count as covered.

#### Scenario: Task finished in the meantime
- **WHEN** a task is finished while another agent writes the digest of its area
- **THEN** its outcome stays visible until a later digest names it

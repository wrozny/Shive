## ADDED Requirements

### Requirement: Text size
The owner SHALL be able to choose a small, normal, large or very large text in the settings, and with Ctrl+Plus, Ctrl+Minus and Ctrl+0 for the normal one. The choice SHALL apply at once and SHALL be remembered. The whole interface SHALL grow with the text, on top of the scale of Windows, also after the window comes to another monitor.

#### Scenario: Choosing in the settings
- **WHEN** the owner chooses *Very large*
- **THEN** the whole interface is 30 % larger at once and after a restart

#### Scenario: Shortcuts
- **WHEN** the owner presses Ctrl+Plus, wherever the keyboard is
- **THEN** the next size applies, and the largest one stays when there is no larger one

#### Scenario: Another monitor
- **WHEN** Windows gives the window another scale
- **THEN** the interface has the new scale of Windows times the choice

### Requirement: Room for the text
The least size of the window SHALL grow with the text. A window that is too small for a new size SHALL grow, but SHALL stay on the screen. Where the least size would not fit on the screen, the text SHALL grow only as far as it does.

#### Scenario: Smallest window
- **WHEN** the window has its least size and the owner chooses *Very large*
- **THEN** the window becomes larger, and everything that was shown before is still shown

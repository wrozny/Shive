# The owner chooses the size of the text

## Why

The text is too small for the owner: 13 px, while Windows itself uses 14 px. And everybody prefers another size.

## What changes

- *Settings*, *Personalization* get *Text size*: *Small*, *Normal*, *Large* and *Very large*, which are 90, 100, 115 and 130 %. It applies at once and is remembered.
- Ctrl+Plus and Ctrl+Minus go to the next size, Ctrl+0 back to the normal one.
- *Normal* becomes 14 px, and small text and headings grow with it. The pictures in `docs/images` show it.
- The whole interface grows with the text. The least size of the window grows too: from 960 × 520 to 1020 × 540 px for the text of 14 px, and with every larger size. So the window is never more crowded than before.

## Impact

- Specs: `desktop-app`.
- Code: `shive`, one more setting in `shive-core`. No migration, because settings are stored by name.
- `raw-window-handle` and `windows-sys` become direct dependencies. Both are in the program already.

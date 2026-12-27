# No grey plate behind an explanation

## Why

Pointing at the *i* beside a mark shows its explanation inside a huge grey rectangle. Clicking the *i* shows it correctly.

Slint draws a frame behind every tooltip, as wide as the preferred width of the content. For text that wraps, this is the width of the whole text in one line.

## What changes

- An explanation tells its true width, so the frame is no wider than the text.
- All tooltips have the corners of that frame, so nothing of it shows at the edges.

## Impact

- Specs: `desktop-app`.
- Code: `controls.slint`.

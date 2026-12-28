# Code within a text is easier to read

## Why

Names such as `markdown.rs` within a sentence are set in a thin and slightly smaller font. Beside the text around them they are hard to read.

## What changes

- Code within a line is bold.

Slint fixes the font and the size of such code, but not its weight. Replacing the font would need an interface that Slint calls unstable. Blocks of code stay as they are: they are whole texts on a surface of their own.

## Impact

- Specs: `desktop-app`.
- Code: `markdown.rs`.

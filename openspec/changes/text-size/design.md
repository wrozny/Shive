# Design

## Everything grows, not the font alone

With a font of 150 % and everything else as it was, the area on a card was cut off and a title had room for one line instead of two. About 300 lengths in the interface are fixed, and that is what makes it calm. So the window is drawn at a larger scale than Windows asks for: the scale of Windows times the choice. Texts, rows, icons and gaps keep their proportions, and every layout that works at 100 % works at 130 %.

- Rejected: a factor in `Theme` for every length. It has to be written 300 times and forgotten never.
- Rejected: `SLINT_SCALE_FACTOR`. Slint reads it once at the start, and it switches off the scale of Windows.

## What the scale of a window needs

Slint converts the pointer, the edges for resizing and the least size with the scale of its window, so these follow by themselves. Three things do not, and `zoom.rs` takes care of them:

- **Another monitor.** Windows tells the window a new scale, and Slint takes it as it is. The interface notices that and has the choice applied again. The scale of Windows comes from Windows every time, so nothing can add up.
- **The least size.** Text of 14 px needs more room than 13 px did, so it is 1020 × 540 instead of 960 × 520: with less, *New task* sticks out of its column in Polish. The backend passes limits on only when they change, and they do not when only the scale does. Therefore they change by a hundredth of a pixel with it. A window that is too small now is made larger before, in pixels of the screen, because the backend would calculate with the scale of Windows.
- **The screen.** The window never gets larger than the screen and is moved back onto it. Where even the least size would not fit, the text grows only as far as it does. The setting keeps the choice, and on a larger monitor it applies in full.

A line of 1 px would be 0.9 px at the small size, and the renderer draws nothing below a whole pixel. So all frames and dividers have the thickness `Theme.line`, which is at least one pixel of the screen.

The shortcuts work in dialogs as well. A dialog is a window of its own for the toolkit and keeps its keys, so the window and the dialogs ask the same rule, `Shortcuts` in `state.slint`.

At the start the window gets the size it would have at 100 %, times the choice. Later a choice leaves the size alone, because the owner has arranged the window. The choice is on the board, and the window appears before the board has been read, so with another size than the normal one it grows after one or two frames. Holding the window back would also hold back the start for everybody.

## The scale of a test window

A window without a display has no handle, so there is neither a scale of Windows nor a screen that limits it. The scenarios show the same everywhere, also on the small screen of CI.

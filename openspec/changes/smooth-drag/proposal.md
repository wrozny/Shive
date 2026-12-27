# A dragged card moves smoothly

## Why

A card that is taken sometimes jitters. There were three reasons:

- In every drag after a successful drop the card first appeared one place further down and then jumped to the pointer. Its place was read after its row had begun to make room for it, which showed only while the glide was off after a drop.
- Near its place the card stuck there, and 20 px away it jumped to the pointer. A hand that moved around this limit made it jump back and forth. The same happened near every gap on the way.
- Every drag began with a jump of 10 px, the distance after which a press counts as a drag.

## What changes

- The card in the hand always follows the pointer. It no longer snaps into a gap it comes close to, but glides into it after the drop.
- It sets out from its place without a jump. The same applies to notes.

The owner asked for this in the notes of the task: taking and dragging a card should be very smooth.

## Impact

- Specs: `desktop-app`. The rule about dragging in `DESIGN.md`.
- Code: `crates/shive/ui`.

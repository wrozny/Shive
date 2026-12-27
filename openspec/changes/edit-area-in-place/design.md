# Design

The chip changes its label for a `Field` without a frame, so the edit ends like every other one.

Agents can add areas meanwhile. Until now that rebuilt all chips, and a field in one of them would have lost its text. So the list of areas is now updated by name: every area keeps its row while others come and go.

- Rejected: one field outside the list that is laid over the chip. It would have to follow the chip when the bar scrolls or changes.

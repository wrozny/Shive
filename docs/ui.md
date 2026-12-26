# The interface as it is

Describes `main`. No plans, no mock-ups. The rules behind it are in [`DESIGN.md`](../DESIGN.md).

![Light theme](images/board-light.png)
![Dark theme](images/board-dark.png)

## Window

1240 × 780 px by default, at least 960 × 520 px. The interface is drawn by `crates/shive/ui`:

| Part | File | Content |
| --- | --- | --- |
| Top bar, 52 px | `app.slint` | Project menu, area chips with the number of open tasks, search |
| Board | `board.slint` | Columns *To do*, *In progress*, *To review*, *Done*; quick-add above the first |
| Panel, 380 px | `panel.slint` | The selected task or the project |
| Toasts | `toasts.slint` | Bottom right corner |

`state.slint` is the boundary to Rust: `State` flows in, `Actions` flow out.

## Screens and states

- **Start** – pulsing placeholder cards until the board is read, usually for less than a frame.
- **No project** – logo, *Open folder…* and *Copy agent command*. Disappears when an agent adds the first project.
- **Project panel** – name and folder, standing notes for agents, overview, one digest per area.
- **Task panel** – area, number, delete, close; title; *Accept* and *Send back* for finished tasks; outcome and files written by the agent; description; notes.
- **Card** – title in at most two lines, area with its dot, orange arrow when sent back, number of notes, task number.

## Actions

| Action | How |
| --- | --- |
| Add a task | Type above *To do*, Enter. It joins the selected area. `Ctrl+N` focuses the field |
| Move or reorder | Drag, or right-click → *Move to* |
| Change the area | Right-click → *Area*, or edit it in the panel |
| Find | `Ctrl+F`, area chips |
| Close the task | `Esc` or × |
| Delete | Right-click or panel; *Undo* in the toast. Removed for good after a week |
| Change the language | Project menu → *Language* |
| Connect an agent | Project menu → *Copy command that connects an agent* |

*Done* is ordered by itself, newest first.

## Tokens

All in `theme.slint`. Surfaces from back to front: `board`, `panel`, `card`, and `field` for text input. Text: `text`, `muted`. Overlays: `hover` 7 %, `selected` 12 %, `pressed` 18 %. Signals: `error`, `warning`, `info`. Sizes: text 13 px, small 12 px, title 18 px, control 32 px, radius 8 px. Font: the Windows system font.

An area takes one of twelve hues, derived from its name. If an alphabetically earlier area already has that hue, the next free one is used.

## Wording

| English | Polish |
| --- | --- |
| To do / In progress / To review / Done | Do zrobienia / W toku / Do sprawdzenia / Gotowe |
| Accept / Send back | Zatwierdź / Zwróć do poprawy |
| Outcome | Wynik |
| Keep in mind, always | Zasady dla agentów |
| Area | Obszar |
| Overview | Opis projektu |

The language follows Windows until another one is chosen in the project menu → *Language*. Translations are gettext files in `crates/shive/lang`; a new language needs its file and a line in `language.rs`. For tests `SHIVE_LANG` replaces the language of Windows.

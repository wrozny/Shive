# The interface as it is

Describes `main`. No plans, no mock-ups. The rules behind it are in [`DESIGN.md`](../DESIGN.md).

![Light theme](images/board-light.png)
![Dark theme](images/board-dark.png)
![Start screen](images/start-light.png)

## Window

1240 × 780 px by default, at least 960 × 520 px, without a frame of Windows. A line of 1 px marks its edge unless it is maximized; the outer 5 px resize it. The interface is drawn by `crates/shive/ui`:

| Part | File | Content |
| --- | --- | --- |
| Top bar, 52 px | `topbar.slint` | Logo, project menu, area chips with the number of open tasks, search, window buttons |
| Start screen | `start.slint` | Takes the place of board and panel while no project is open |
| Board | `board.slint` | Columns *To do*, *In progress*, *To review*, *Done*; quick-add above the first |
| Panel, 380 px | `panel.slint` | The selected task or the project |
| Toasts | `toasts.slint` | Bottom right corner |
| Menus | `menu.slint` | 260 px wide, moved to stay inside the window, scrolling when taller than it |

`state.slint` is the boundary to Rust: `State` flows in, `Actions` flow out.

## Screens and states

- **Start** – pulsing placeholder cards until the board is read, usually for less than a frame.
- **Start screen** – logo, *Open project…*, *Copy agent command*, the recent projects with their folders, and the languages. The first project an agent adds opens by itself; later ones only join the list.
- **Project menu** – *Open project…*, *Close project*, recent projects, language, *Copy agent command*, *Remove this project from Shive*.
- **Card menu** – *Move to* with the four columns, *Area* with all areas, *Delete task*.
- **Project panel** – name and folder, standing notes for agents, overview, one digest per area.
- **Task panel** – area, number, delete, close; title; *Accept* and *Send back* for finished tasks; outcome and files written by the agent; description; notes.
- **Card** – title in at most two lines, area with its dot, orange arrow when sent back, number of notes, task number.

## Actions

| Action | How |
| --- | --- |
| Add a task | Type above *To do*, Enter. It joins the selected area. `Ctrl+N` focuses the field |
| Open or change the project | Project menu, or the list on the start screen |
| Close the project | Project menu → *Close project*. The next start shows the start screen as well |
| Move or reorder | Drag, or right-click → a column |
| Change the area | Right-click → an area, or edit it in the panel |
| Open the card menu by keyboard | Menu key or `Shift+F10` |
| Move or maximize the window | Drag or double-click an empty part of the top bar |
| Find | `Ctrl+F`, area chips |
| Close the task | `Esc` or × |
| Delete | Right-click or panel; *Undo* in the toast. Removed for good after a week |
| Remove a project | Project menu, or the bin on the start screen; *Undo* in the toast |
| Change the language | Project menu, or the bottom of the start screen |
| Connect an agent | *Copy agent command* in the project menu or on the start screen |

*Done* is ordered by itself, newest first.

## Tokens

All in `theme.slint`. Surfaces from back to front: `board`, `panel`, `card`, and `field` for text input. Text: `text`, `muted`. Overlays: `hover` 7 %, `selected` 12 %, `pressed` 18 %. Signals: `error`, `warning`, `info`. Durations: `quick` 120 ms for states, `glide` 160 ms for cards that change their place. Sizes: text 13 px, small 12 px, title 18 px, control 32 px, menu row 28 px, radius 8 px. Font: the Windows system font.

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
| Open project… / Close project | Otwórz projekt… / Zamknij projekt |
| Recent projects | Ostatnie projekty |

The first start takes the language of Windows, or English when there is no translation, and remembers it. Translations are gettext files in `crates/shive/lang`; a new language needs its file and a line in `language.rs`. For tests `SHIVE_LANG` replaces the language of Windows.

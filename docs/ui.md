# The interface as it is

Describes `main`. No plans, no mock-ups. The rules behind it are in [`DESIGN.md`](../DESIGN.md).

![Light theme](images/board-light.png)
![Dark theme](images/board-dark.png)
![Start screen](images/start-light.png)
![Creating a project](images/create-light.png)
![Settings](images/settings-light.png)
![Deleting a project](images/delete-project-light.png)
![Archived tasks](images/archive-light.png)
![Questions of an agent](images/questions-light.png)
![Settings of a project](images/project-settings-light.png)
![A task in the large view](images/large-view-light.png)
![Delegating tasks](images/delegate-light.png)
![Agents at work](images/agents-light.png)
![Conversation of an agent](images/conversation-light.png)
![A formatted outcome](images/outcome-light.png)

## Window

1240 × 780 px by default, at least 1020 × 540 px, both times the size of the text, without a frame of Windows. A line of 1 px marks its edge unless it is maximized; the outer 5 px resize it. The interface is drawn by `crates/shive/ui`:

| Part | File | Content |
| --- | --- | --- |
| Top bar, 52 px | `topbar.slint` | Logo, project menu, area chips with the number of open tasks, *+* for a new area, a list of all areas when they do not fit, search, a blue sign while a newer version waits for a restart, window buttons |
| Start screen | `start.slint` | Takes the place of board and panel while no project is open |
| Board | `board.slint` | Columns *To do*, *In progress*, *To review*, *Done*; the button *New task* above the first |
| Panel, 380 px | `panel.slint` | The selected task, or a line that says how to see one |
| Large view | `task-dialog.slint` | Dialog with the selected task, 32 px from the sides of the window, at most 1200 px wide |
| Parts of a task | `task.slint` | Everything the panel and the large view show of a task |
| Formatted texts | `markdown.slint` | Outcome, digests, questions, descriptions, notes and overview as Markdown, in blocks prepared by `markdown.rs` |
| Toasts | `toasts.slint` | Bottom right corner, in front of dialogs |
| Menus | `menu.slint` | 260 px wide, moved to stay inside the window, scrolling when taller than it |
| Dialogs | `dialog.slint` | Card above everything below the top bar, which is dimmed |
| Settings of the project | `project.slint` | Dialog of 760 px, nearly as high as the window |
| Settings | `settings.slint` | Dialog of 760 × 480 px, tabs on the left, one row per setting |
| Check mark, explanation | `controls.slint` | `Check`, and `InfoButton` with a text of 260 px |
| Drop-down list | `select.slint` | Field with the current option, opens a menu of its width |
| Notes | `notes.slint` | Fields on cards, 6 px apart; with more than one each has a handle |
| Delegating | `delegate.slint` | Dialog of 940 px, nearly as high as the window, with the tabs *Tasks* and *Agents* |
| Archive | `archive.slint` | Dialog of 520 px with the archived tasks |
| Projects | `projects.slint` | The list of all projects, on the start screen and as a dialog of 520 px |
| New project | `create.slint` | Dialog of 520 px with a name, a place and the folder they make |

`state.slint` is the boundary to Rust: `State` flows in, `Actions` flow out.

## Screens and states

- **Start** – pulsing placeholder cards until the board is read, usually for less than a frame.
- **Start screen** – logo, *Open project…*, *Create project…*, *Copy agent command*, the recent projects with their folders, and *Settings*. The first project an agent adds opens by itself; later ones only join the list.
- **Project menu** – *Open project…*, *Create project…*, *Recent projects*, *Delegate tasks…*, *Close project*, *Archived tasks*, *Copy agent command*, *This project's settings*, *Settings*.
- **Recent projects** – list beside the project menu: the ten projects used last, and *More projects…* when there are more, which opens the list of all of them as a dialog. Opens by pointing or clicking.
- **Create project** – dialog with the cursor in *Name*, the *Place* with *Change…*, the folder that will be made, *Tasks in the project folder*, *Cancel* and *Create*. The place is the folder in which the last project lies, or *Documents*. The dialog closes when the project is open; a refusal is a toast, and what was typed stays.
- **Settings** – dialog with two tabs. *Personalization*: language, theme (*Same as Windows*, *Light*, *Dark*) and text size (*Small*, *Normal*, *Large*, *Very large*: 90, 100, 115 and 130 % of the whole interface). *Danger*, in red: all projects, also those taken off the lists, each with *Delete…*.
- **Delete this project?** – dialog above the settings: what is deleted and what stays, the project with its folder and number of tasks, *Cancel* and *Confirm*, which counts down five seconds first.
- **Archived tasks** – dialog with the archived tasks of the project, the latest first. A click opens one in the panel, the arrow brings it back.
- **Card menu** – *Move to* with the four columns, *Priority*, *Area* with all areas, *Archive* and *Archive all* in *Done*, *Delete task*.
- **Column menu** – *Sort*, and in *Done* also *Archive all*. A click on the name of a column opens it, as long as the column has cards.
- **Delegate tasks** – dialog with two tabs. *Tasks*: on the left the tasks that are ready or were left by their agent, each with a check mark, and *Choose several* for the whole project, an area or none, and below them *Delegate*, where messages do not cover it; on the right *Agent*, *Model*, *Effort*, *What matters this time*, and the standing notes of the owner to stress. Opening *Model* shows the known models at once and asks the program for new ones, with *Checking…* above the list meanwhile. Levels of effort have the names of the app they belong to, such as *Extra* in Claude Code and *Extra High* in Codex, and are not translated. It begins with the open task. Without tasks the words alone are enough, and the agent adds them to the board. *Agents*: who works, with model and effort, tasks, folder, the last words and *Stop*; below them those that have finished, failed or were stopped in the last week. A click on one that Shive has started opens its conversation in place of the list: in the head an arrow back, the agent and *Stop*, below it all that the agent said, formatted, and every tool it used as one grey line, without the result. It goes on by itself and stays at the end, unless the owner scrolls up. Agents from other conversations are listed while they have a task, without *Stop* and without a conversation. Each window also asks both programs once by itself when the dialog is opened first. If one does not tell its models, *Check again* stands in place of *Model*. Of several copies of Codex the newest counts, also that of its desktop app. A program that is not installed is named with its command.
- **This project's settings** – dialog with the name and the folder, *Tasks in the project folder*, standing notes for agents, *Instructions for delegated agents*, the overview and one digest per area.
- **No task selected** – the panel keeps its place and says *Choose a task to see it here.*
- **Task panel** – area, number, large view, delete, close; title; *Accept* and *Send back* for finished tasks, which in *To review* open the task below, or the topmost one after the last, here and in the large view; *Archive* or *Bring back* for accepted ones; priority (*Urgent*, *Normal*, *Whenever*) and the marks *I'm not sure about this* and *Remember this*, each with an explanation; questions with their answers; outcome, *Worktree* and files written by the agent; description; notes. *Agent* names the program that has a task in progress, whether its conversation is open, and when it called Shive last. *Worktree* tells in which checkout an agent took the task up last: relative to the folder of the project, in full outside of it, or *Main project folder*. It appears as soon as the agent tells it, and is missing while Shive does not know.
- **Formatted text** – headings, lists with bullets, numbers or boxes, 20 px per level, tables with a head, quotes with a line on the left, blocks of code on a surface of their own, code within a line in bold, links. A table is as wide as its content asks for and scrolls sideways when even its longest words do not fit. Every block can be selected on its own; the button beside *Outcome* copies all of it as the agent wrote it. Descriptions, notes and the overview show their source as soon as they are clicked or reached with Tab, with the cursor at the end of the paragraph that was clicked, and are formatted again after the edit.
- **Large view** – the task of the panel in a dialog. In the head, which does not scroll: area, number, *Accept*, *Send back*, *Archive*, *Bring back*, delete, close; title; priority and marks. Below it two columns that scroll on their own: outcome, worktree, files and description on the left, questions and notes on the right. After the last decision in *To review* the dialog closes. For one second after a decision, *Next to review* or *Add next task* these buttons are grey, so that a double click counts once. A task whose questions were just answered stays, so that the answers can be corrected, and offers *Next to review*. A task in *To do* offers *Add next task*. The dialog also closes when its task leaves the panel.
- **Draft** – a task without a title: *Untitled* in muted text. Without any text it disappears when it is left.
- **Note** – a field that shows its frame when pointed at; *Agent* above a note written by one. The six dots on the right are its handle, the × deletes it.
- **Waiting for an answer** – the notes with the proposal move above the questions, *Accept* and *Send back* are gone. The last answer sends the task to the top of *To do*, where the answers can still be changed. Once an agent works on it they are plain text.
- **Card** – title in at most two lines, area with its dot, double arrow up for urgent and arrow down for whenever, red triangle while a question is open, yellow triangle from the moment it is sent back or answered until an agent starts it, number of notes, task number. In *In progress* a blue pulse line says that the conversation of its agent is open, a grey broken one that it has ended; without either Shive does not know. A blue dot in the upper right corner marks what the files of `.shive` have changed, until the task is opened.

## Actions

| Action | How |
| --- | --- |
| Add a task | *New task* above *To do*, or `Ctrl+N`. An empty task opens in the panel with the cursor in the title; Enter saves it. It joins the selected area |
| Open or change the project | Project menu → *Open project…* or *Recent projects*, or the list on the start screen |
| Create a project | Project menu or start screen → *Create project…*, a name, Enter. Shive makes an empty folder; one that exists is opened as it is |
| Keep the tasks in the project folder | *Tasks in the project folder* in *This project's settings*, or in *Create project*. Off by default. A folder that brings `.shive` along turns it on. Turning it off removes the files; *Undo* in the toast. A toast tells when the folder disappears, cannot be written, or has a file with a Git conflict or without text. One more tells how many tasks the files have changed since the last time: to review, new, changed |
| Close the project | Project menu → *Close project*. The next start shows the start screen as well |
| Move or reorder | Drag, or right-click → a column |
| Change the priority | Panel, or right-click → *Priority*. The card stays in its place |
| Answer an agent | Click an option, or type an own answer and press Ctrl+Enter |
| Change the area | Right-click → an area, or the list at the top of the panel |
| Add an area | *+* behind the areas adds a chip in which the name is typed, Enter |
| Rename an area | Right-click on it → *Rename*, then type in the chip itself. Its colour follows the name |
| Remove an area | Right-click on it → *Remove area*, once it has no tasks and no digest; *Undo* in the toast |
| Reach an area that does not fit | Turn the wheel over the areas, or the arrow behind them |
| Open the card menu by keyboard | Menu key or `Shift+F10` |
| Move or maximize the window | Drag or double-click an empty part of the top bar |
| Find | `Ctrl+F`, area chips |
| Close the task | `Esc` or × |
| Read a task in the large view | The two arrows at the top of the panel; `Esc` leads back to the panel |
| Add several tasks in a row | Large view of a task in *To do* → *Add next task* or `Ctrl+N`; the cursor is in the title |
| Review several tasks in a row | Open a task in *To review*, in the panel or in the large view → *Accept* or *Send back*; the one below opens by itself |
| Take back a decision | `Ctrl+Z` on the board or in the large view, also several times: the last card that was put into another column goes back to its place and opens. If a message with *Undo* is newer, that comes first. In a text the key belongs to the text. What an agent has gone on with stays |
| Copy an outcome | The button beside *Outcome*; a part of it by selecting and `Ctrl+C` |
| Edit a note | Click its text |
| Move a note | Drag its handle, or click it for *Move up* and *Move down* |
| Archive a task | Panel or right-click in *Done*; *Undo* in the toast. Happens by itself after 24 hours in *Done* |
| Sort a column | Click its name → *Sort*: tasks with a question first, then those that came back, then urgent before normal before whenever, and equal ones by age. Takes the whole column, also what a filter hides. Happens once; afterwards cards move by hand again. *Undo* in the toast |
| Archive everything in *Done* | Click *Done* → *Archive all*, or right-click one of its cards. Takes what is shown, so an area or a search narrows it down; one *Undo* in the toast brings all of it back |
| Look into the archive | Project menu → *Archived tasks* |
| Delete | Right-click or panel; *Undo* in the toast. Removed for good after a week |
| Take a project off the lists | × beside it, wherever projects are listed; *Undo* in the toast. Its tasks stay, and opening its folder brings it back |
| Delete a project with its data | *Settings* → *Danger* → *Delete…*, then *Confirm*; *Undo* in the toast right afterwards |
| Change the language | *Settings*, the last row of the project menu and a button on the start screen |
| Change the theme | *Settings* → *Theme* |
| Change the size of the text | *Settings* → *Text size*; `Ctrl +`, `Ctrl -`, and `Ctrl 0` for the normal one, everywhere |
| Close a dialog | `Esc`, ×, or a click beside it |
| Delegate tasks | Project menu → *Delegate tasks…*, choose tasks and a model → *Delegate*. The agent goes on when Shive is closed. A toast tells how it ended, and its conversation is archived |
| See who works | The pulse line on a card, or *Delegate tasks…* → *Agents* |
| Read what an agent does or did | *Delegate tasks…* → *Agents* → click the agent; `Esc` or the arrow leads back to the list. Kept for the 20 latest agents of a project, for a week |
| Stop a delegated agent | *Delegate tasks…* → *Agents* → *Stop* |
| Change to a newer version | After an update a toast offers *Restart Shive* and stays until it is closed; the sign in the top bar does the same. What was typed is kept, and the same project opens |
| Connect an agent | *Copy agent command* in the project menu or on the start screen |

A task is ready for agents as soon as it has a title. Every project numbers its tasks from #1.

*To do* is ordered by hand and on demand by *Sort*. A new task goes to its end, one that comes back to its top. Agents take the most urgent task first and among equal ones the upper one. *Done* is ordered by itself, newest first.

## Tokens

All in `theme.slint`. Surfaces from back to front: `board`, `panel`, `card`, and `field` for text input. Behind a dialog: `scrim`, black with 50 %. Text: `text`, `muted`. Overlays: `hover` 7 %, `selected` 12 %, `pressed` 18 %. Signals: `error`, `warning`, `info`. Durations: `quick` 120 ms for states, `glide` 160 ms for cards that appear or change their place. Sizes at the normal size of the text: text 14 px, small 13 px, title 19 px, headings within a text 18, 16 and 14 px, control 32 px, menu row 28 px, radius 8 px. Font: the Windows system font, `mono` for blocks of code.

An area takes one of twelve hues, derived from its name. If an alphabetically earlier area already has that hue, the next free one is used.

## Wording

| English | Polish |
| --- | --- |
| To do / In progress / To review / Done | Do zrobienia / W toku / Do sprawdzenia / Gotowe |
| Accept / Send back | Zatwierdź / Zwróć do poprawy |
| New task / Untitled | Nowe zadanie / Bez tytułu |
| Archive / Archive all / Archived tasks / Bring back | Archiwizuj / Archiwizuj wszystko / Archiwum zadań / Przywróć na tablicę |
| Open large view | Otwórz duży widok |
| Add next task / Next to review | Dodaj następne zadanie / Następne do sprawdzenia |
| Outcome / Copy outcome | Wynik / Kopiuj wynik |
| Worktree / Main project folder | Worktree / Główny katalog projektu |
| Keep in mind, always | Zasady dla agentów |
| Area / Add area / Remove area | Obszar / Dodaj obszar / Usuń obszar |
| Overview | Opis projektu |
| Delegate tasks / Delegate / Stop | Deleguj zadania / Deleguj / Zatrzymaj |
| Tasks / Agents | Zadania / Agenci |
| Conversation / All agents | Rozmowa / Wszyscy agenci |
| Its agent is on it / Its agent has left | Agent jest przy zadaniu / Agent odszedł od zadania |
| There is a newer version / Restart Shive | Jest nowsza wersja / Uruchom ponownie |
| Check again | Sprawdź ponownie |
| Instructions for delegated agents | Instrukcje dla delegowanych agentów |
| Priority: Urgent / Normal / Whenever | Priorytet: Pilne / Zwykłe / Przy okazji |
| I'm not sure about this / Remember this | Mam wątpliwości / Zapamiętaj to |
| Questions for you / Your own answer | Pytania do Ciebie / Własna odpowiedź |
| Waiting for your answer | Czeka na Twoją odpowiedź |
| An agent has already worked on this | Agent już nad tym pracował |
| Sort / Column sorted | Sortuj / Posortowano kolumnę |
| This project's settings | Ustawienia tego projektu |
| Open project… / Create project… / Close project | Otwórz projekt… / Utwórz projekt… / Zamknij projekt |
| Name / Place / Change… / Create | Nazwa / Miejsce / Zmień… / Utwórz |
| Tasks in the project folder / Changed outside of Shive | Zadania w folderze projektu / Zmienione poza Shive |
| Recent projects / More projects… | Ostatnie projekty / Więcej projektów… |
| Settings / Personalization / Danger | Ustawienia / Personalizacja / Niebezpieczne |
| Delete… / Cancel / Confirm | Usuń… / Anuluj / Potwierdź |
| Theme: Same as Windows / Light / Dark | Motyw: Jak w systemie Windows / Jasny / Ciemny |
| Text size: Small / Normal / Large / Very large | Wielkość tekstu: Mała / Zwykła / Duża / Bardzo duża |

The first start takes the language of Windows, or English when there is no translation, and remembers it. Translations are gettext files in `crates/shive/lang`; a new language needs its file and a line in `language.rs`. For tests `SHIVE_LANG` replaces the language of Windows.

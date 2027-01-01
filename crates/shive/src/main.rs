#![windows_subsystem = "windows"]

mod agents;
mod board;
mod folders;
mod language;
mod markdown;
mod update;
mod worker;
mod zoom;

use board::Board;
use slint::{ComponentHandle, DataTransfer, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::path::Path;

slint::include_modules!();

thread_local! {
    /// Lives on the UI thread only; the storage thread reaches it through the event loop.
    static BOARD: RefCell<Option<Board>> = const { RefCell::new(None) };
}

fn with_board(action: impl FnOnce(&mut Board)) {
    BOARD.with_borrow_mut(|board| board.as_mut().map(action));
}

/// The same from another thread.
fn later(action: impl FnOnce(&mut Board) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || with_board(action));
}

fn main() -> Result<(), slint::PlatformError> {
    let app = App::new()?;
    // Until the board says which language the owner uses.
    language::apply(language::of_windows());
    let worker = worker::Worker::start(|event| later(|b| b.handle(event)));
    BOARD.set(Some(Board::new(&app, worker)));
    connect(&app);
    app.global::<State>().set_order_words(update::words().into());

    app.window().on_close_requested({
        let app = app.as_weak();
        move || {
            app.upgrade().into_iter().for_each(|app| leave(&app));
            slint::CloseRequestResponse::KeepWindowShown
        }
    });

    app.show()?;
    slint::run_event_loop_until_quit()?;
    app.hide()?;
    if BOARD.take().is_some_and(Board::finish) {
        update::start(&app.global::<State>().get_order_words())
            .map_err(|error| slint::PlatformError::Other(error.to_string()))?;
    }
    Ok(())
}

/// Ends the program once the text being typed is saved.
fn leave(app: &App) {
    // Moving the focus saves it, but only after this event.
    app.invoke_end_edit();
    slint::Timer::single_shot(std::time::Duration::from_millis(1), || {
        let _ = slint::quit_event_loop();
    });
}

fn connect(app: &App) {
    app.global::<Focus>().on_release({
        let app = app.as_weak();
        move || app.upgrade().into_iter().for_each(|app| app.invoke_end_edit())
    });

    app.on_rescaled(|| with_board(|b| b.rescaled()));

    app.on_minimize({
        let app = app.as_weak();
        move || app.upgrade().into_iter().for_each(|app| app.window().set_minimized(true))
    });

    app.global::<Format>().on_blocks(|text, strong| ModelRc::new(VecModel::from(markdown::blocks(&text, strong))));

    let actions = app.global::<Actions>();
    actions.on_open_project(|id| with_board(|b| b.open_project(id.into())));
    actions.on_choose_folder({
        let app = app.as_weak();
        move || {
            let Some(app) = app.upgrade() else { return };
            folders::choose(app.window(), None, |folder| later(move |b| b.open_folder(folder)));
        }
    });
    actions.on_suggest_place(|| with_board(|b| b.suggest_place()));
    actions.on_choose_place({
        let app = app.as_weak();
        move |now| {
            let Some(app) = app.upgrade() else { return };
            folders::choose(app.window(), Some(now.as_str().into()), |place| later(move |b| b.set_place(&place)));
        }
    });
    actions.on_new_folder(|place, name| match name.trim() {
        "" => SharedString::new(),
        name => Path::new(&place).join(name).to_string_lossy().as_ref().into(),
    });
    actions.on_create_project(|place, name, shared| {
        with_board(|b| b.create_project(place.as_str().into(), name.into(), shared));
    });
    actions.on_share_project(|shared| with_board(|b| b.share_project(shared)));
    actions.on_close_project(|| with_board(Board::close_project));
    actions.on_remove_project(|id| with_board(|b| b.remove_project(id.into())));
    actions.on_hide_project(|id| with_board(|b| b.hide_project(id.into())));
    actions.on_agent_command(agent_command);
    actions.on_command_copied(|| with_board(|b| b.toast(ToastKind::CommandCopied, String::new(), None)));

    actions.on_choose_language(|place| with_board(|b| b.choose_language(place as usize)));
    actions.on_choose_text_size(|place| with_board(|b| b.choose_text_size(place)));
    actions.on_choose_theme(|place| with_board(|b| b.choose_theme(place as usize)));

    actions.on_show_area(|area| with_board(|b| b.show_area(area.into())));
    actions.on_add_area(|name| with_board(|b| b.add_area(name.into())));
    actions.on_rename_area(|old, new| with_board(|b| b.rename_area(old.into(), new.into())));
    actions.on_remove_area(|name| with_board(|b| b.remove_area(name.into())));
    actions.on_search(|query| with_board(|b| b.search(query.into())));

    // Slint reports the end of an edit only after the key that ended it. A title that is being typed
    // has to be saved first, or its task would be discarded as an empty one.
    actions.on_add_task(|| slint::Timer::single_shot(std::time::Duration::ZERO, || with_board(Board::add_task)));
    actions.on_open_task(|id| with_board(|b| b.open_task(id.into())));
    actions.on_move(|id, column| with_board(|b| b.move_task(id.into(), column as usize)));
    actions.on_decide(|id, column| {
        let mut went_on = false;
        with_board(|b| went_on = b.decide(id.into(), column as usize));
        went_on
    });
    actions.on_undo(|| with_board(Board::undo));
    actions.on_drag_data(|id| DataTransfer::from(SharedString::from(id.to_string())));
    actions.on_drop(|id, column, slot| with_board(|b| b.drop_task(id.into(), column as usize, slot as usize)));
    actions.on_edit_title(|id, text| with_board(|b| b.edit_title(id.into(), text.into())));
    actions.on_edit_area(|id, text| with_board(|b| b.edit_area(id.into(), text.into())));
    actions.on_edit_body(|id, text| with_board(|b| b.edit_body(id.into(), text.into())));
    actions.on_set_priority(|id, place| with_board(|b| b.set_priority(id.into(), place as usize)));
    actions.on_set_unsure(|id, unsure| with_board(|b| b.set_unsure(id.into(), unsure)));
    actions.on_set_remember(|id, remember| with_board(|b| b.set_remember(id.into(), remember)));
    actions.on_answer(|question, text| with_board(|b| b.answer(question.into(), text.into())));
    actions.on_sort_column(|column| with_board(|b| b.sort_column(column as usize)));
    actions.on_archive_task(|id| with_board(|b| b.archive_task(id.into())));
    actions.on_archive_done(|| with_board(Board::archive_done));
    actions.on_restore_task(|id| with_board(|b| b.restore_task(id.into())));
    actions.on_copy_outcome(|| with_board(Board::copy_outcome));
    actions.on_delete_task(|id| with_board(|b| b.delete_task(id.into())));

    actions.on_add_note(|task, text| with_board(|b| b.add_note(task.into(), text.into())));
    actions.on_edit_note(|id, text| with_board(|b| b.edit_note(id.into(), text.into())));
    actions.on_move_note(|id, slot| with_board(|b| b.move_note(id.into(), slot.max(0) as usize)));
    actions.on_delete_note(|id| with_board(|b| b.delete_note(id.into())));
    actions.on_edit_overview(|text| with_board(|b| b.edit_overview(text.into())));

    actions.on_edit_instructions(|text| with_board(|b| b.edit_instructions(text.into())));

    actions.on_begin_order(|| with_board(Board::begin_order));
    actions.on_ask_for_models(|| with_board(|b| b.look_for_programs(true)));
    actions.on_choose_program(|place| with_board(|b| b.choose_program(place as usize)));
    actions.on_choose_model(|place| with_board(|b| b.choose_model(place as usize)));
    actions.on_choose_effort(|place| with_board(|b| b.choose_effort(place as usize)));
    actions.on_pick_task(|id| with_board(|b| b.pick_task(id.into())));
    actions.on_pick_tasks(|area| with_board(|b| b.pick_tasks(&area)));
    actions.on_pick_none(|| with_board(Board::pick_none));
    actions.on_stress_note(|id| with_board(|b| b.stress_note(id.into())));
    actions.on_delegate(|words| with_board(|b| b.delegate(words.into())));
    actions.on_stop_run(|id| with_board(|b| b.stop_run(id.into())));
    actions.on_read_run(|id| with_board(|b| b.read_run(id.into())));

    actions.on_restart({
        let app = app.as_weak();
        move || {
            with_board(Board::restart);
            app.upgrade().into_iter().for_each(|app| leave(&app));
        }
    });
    actions.on_toast_action(|id| with_board(|b| b.toast_action(id)));
    actions.on_dismiss_toast(|id| with_board(|b| b.dismiss_toast(id)));
}

/// Registers the MCP server that is installed next to this executable.
fn agent_command() -> SharedString {
    let server = std::env::current_exe().unwrap_or_default().with_file_name("shive-mcp.exe");
    format!("claude mcp add --scope user shive -- \"{}\"", server.display()).into()
}

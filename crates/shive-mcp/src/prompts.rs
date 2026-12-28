//! Prompt templates offered to MCP clients: the three recurring steps of working with a board.

use serde_json::{Value, json};

pub fn definitions() -> Value {
    json!([
        {
            "name": "plan",
            "title": "Plan the route",
            "description": "Split a goal into tasks on the Shive board",
            "arguments": [{ "name": "goal", "description": "What you want to achieve", "required": true }]
        },
        {
            "name": "next",
            "title": "Do the next task",
            "description": "Catch up on the context and do the next task",
            "arguments": [{ "name": "area", "description": "Area, e.g. ui (optional)", "required": false }]
        },
        {
            "name": "digest",
            "title": "Digest finished work",
            "description": "Fold the outcomes of finished tasks into short digests per area"
        }
    ])
}

pub fn render(name: &str, arguments: &Value) -> Option<String> {
    let argument = |key: &str| arguments[key].as_str().unwrap_or_default().trim().to_owned();
    Some(match name {
        "plan" => format!(
            "Plan the route to this goal on the Shive board: {}\n\n\
             1. Call `brief` and treat the owner notes as binding.\n\
             2. Look into the code only for what `brief` does not explain.\n\
             3. Split the goal into small tasks that can each be finished and checked on their own, in working order.\n\
             4. Describe in each task why it is needed, what the owner can do afterwards, where in the project, and how to tell it is done, in two to five short sentences or points. Reuse existing areas.\n\
             5. Check the route as a whole: after every task the app has to be usable, and nothing may be missing between them.\n\
             6. Add all of them with one `add_tasks` call. Mark with `unsure` what I have to decide first. Do not start working on them.\n\n\
             Finish with a short list of the tasks and the decisions I should confirm.",
            argument("goal")
        ),
        "next" => {
            let area = argument("area");
            let call = if area.is_empty() { "`brief`".to_owned() } else { format!("`brief` with area=\"{area}\"") };
            format!(
                "Do the next task on the Shive board.\n\n\
                 1. Call {call}. Owner notes are binding.\n\
                 2. Claim the first task under Next with `start_task`. It is a direction, not a specification: fill its gaps. If it is marked as unsure, propose with `ask_owner` and stop.\n\
                 3. Do it and check the result by using it as I will.\n\
                 4. Hand it over with `finish_task`. Begin the summary with the result in one plain sentence. Then tell an agent that will not see the diff what works now, where it is, which decisions were made and what to watch out for. For a fix that leaves nothing to know, one line and `routine` are enough.\n\
                 5. If new work turned up, add it with `add_tasks` instead of widening the task."
            )
        }
        "digest" => "Fold the finished tasks on the Shive board, so that the next agent does not have to read them.\n\n\
             1. Call `brief`. The section about finished tasks shows which areas lack a current digest.\n\
             2. For each of these areas call `brief` with the area and merge its digest with the new outcomes.\n\
             3. Save the result with `write_digest` and list the tasks it contains in `covers`. Describe the current state, not history: what exists, where it is, which decisions hold and what the pitfalls are. List fixes that changed nothing of this in `covers` without describing them. The first line is one sentence about the whole area.\n\
             4. If the picture of the whole project changed, update the overview with `write_digest` without an area."
            .to_owned(),
        _ => return None,
    })
}

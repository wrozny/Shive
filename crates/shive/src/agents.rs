//! Claude Code and Codex as programs: which models they offer, and the conversations that Shive
//! starts with them. Nothing outside of this file knows their options or the form of their answers.

use serde_json::{Value, json};
use shive_core::{Process, Run, RunState, Store, board_path};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    ffi::OsString,
    fs::File,
    io::{BufRead, BufReader, Read, Seek, SeekFrom, Write},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};

/// The programs belong to a terminal and would open one.
const NO_WINDOW: u32 = 0x0800_0000;

/// How long a program may take to name its models.
const PATIENCE: Duration = Duration::from_secs(60);

/// How much of the end of a conversation is read to see how it stands.
const TAIL: u64 = 256 * 1024;

/// The longest text kept of what an agent said.
const WORDS: usize = 300;

/// Families of models, the strongest of each maker first. The programs put the newest model of a
/// family before its older ones, but do not tell which family is stronger.
const FAMILIES: [&str; 8] = ["opus", "sonnet", "fable", "haiku", "astra", "sol", "terra", "luna"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Program {
    Claude,
    Codex,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    /// What the program wants to be told.
    pub id: String,
    pub name: String,
    /// Empty when it cannot be chosen.
    pub efforts: Vec<String>,
}

/// What a new conversation is to do and how.
pub struct Order {
    pub project: i64,
    pub root: String,
    pub program: Program,
    pub model: Model,
    /// Empty for the one the model takes by itself.
    pub effort: String,
    pub tasks: Vec<Job>,
    /// Standing notes of the owner that matter most this time.
    pub notes: Vec<String>,
    /// What the owner has written for this time.
    pub words: String,
    /// What the owner tells every agent in this project.
    pub instructions: String,
}

pub struct Job {
    pub id: i64,
    pub number: i64,
    pub title: String,
}

impl Program {
    pub const ALL: [Program; 2] = [Program::Claude, Program::Codex];

    pub fn command(self) -> &'static str {
        match self {
            Program::Claude => "claude",
            Program::Codex => "codex",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Program::Claude => "Claude Code",
            Program::Codex => "Codex",
        }
    }

    pub fn named(command: &str) -> Option<Program> {
        Program::ALL.into_iter().find(|p| p.command() == command)
    }

    /// What its maker calls a level of effort in the app. The commands tell only their own words.
    pub fn effort_name(self, effort: &str) -> String {
        let name = match (self, effort) {
            (Program::Claude, "xhigh") => "Extra",
            (Program::Codex, "low") => "Light",
            (Program::Codex, "xhigh") => "Extra High",
            _ => {
                let mut letters = effort.chars();
                return letters.next().into_iter().flat_map(char::to_uppercase).chain(letters).collect();
            }
        };
        name.into()
    }

    /// Where it is installed. Of several copies the newest: the makers offer a model only to
    /// versions that know it, and the app of Codex brings a copy that is often ahead of the one on
    /// the PATH.
    pub fn find(self) -> Option<PathBuf> {
        let folders = std::env::var_os("PATH").unwrap_or_default();
        let on_path = std::env::split_paths(&folders).find_map(|folder| self.file_in(&folder));
        let copies = self.folders_of_app().into_iter().filter_map(|folder| self.file_in(&folder));
        // Among equal versions the last one is taken.
        let mut files: Vec<PathBuf> = copies.chain(on_path).collect();
        if files.len() > 1 {
            files.sort_by_cached_key(|file| version(file));
        }
        files.pop()
    }

    fn file_in(self, folder: &Path) -> Option<PathBuf> {
        // Installed with npm it is a script.
        let files = ["exe", "cmd"].map(|kind| folder.join(format!("{}.{kind}", self.command())));
        files.into_iter().find(|file| file.is_file())
    }

    /// Where the desktop app of the same maker keeps its copies.
    fn folders_of_app(self) -> Vec<PathBuf> {
        let Some(local) = std::env::var_os("LOCALAPPDATA").filter(|_| self == Program::Codex) else {
            return Vec::new();
        };
        let folders = std::fs::read_dir(Path::new(&local).join("OpenAI").join("Codex").join("bin"));
        folders.into_iter().flatten().flatten().map(|folder| folder.path()).collect()
    }

    /// Asks an installed program for its models, the preferred ones first. This sends nothing to a
    /// model. `None` when it does not tell them.
    pub fn models(self, file: &Path) -> Option<Vec<Model>> {
        let mut command = hidden(file);
        let hello = r#"{"type":"control_request","request_id":"1","request":{"subtype":"initialize"}}"#;
        let (options, question) = match self {
            // Without the hooks and plugins of the owner, which would run for nothing.
            Program::Claude => (
                "-p --safe-mode --no-session-persistence --input-format stream-json --output-format stream-json --verbose",
                hello,
            ),
            Program::Codex => ("debug models", ""),
        };
        let answer = ask(command.args(options.split(' ')), question)?;
        let values = || answer.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok());
        let models: Vec<Model> = match self {
            Program::Claude => {
                let hello = values().find(|v| v["type"] == "control_response")?;
                let listed = hello["response"]["response"]["models"].as_array()?.clone();
                // The default is one of the others.
                listed.iter().filter(|m| m["value"] != "default").filter_map(claude_model).collect()
            }
            Program::Codex => {
                let catalogue = values().find(|v| v["models"].is_array())?;
                let listed = catalogue["models"].as_array()?.clone();
                listed.iter().filter(|m| m["visibility"] == "list").filter_map(codex_model).collect()
            }
        };
        Some(preferred(models)).filter(|models| !models.is_empty())
    }

    /// The command that begins a conversation. Nobody can answer its questions, so a second model
    /// decides what is allowed, and only the board is allowed without asking.
    fn conversation(self, file: &Path, order: &Order, run: i64) -> std::io::Result<Command> {
        let mut command = hidden(file);
        let server = std::env::current_exe()?.with_file_name("shive-mcp.exe");
        let server = server.to_string_lossy();
        // The server has to open the same board and to know for whom it works. Codex does not pass
        // its surroundings on.
        let home = std::env::var("SHIVE_HOME").ok().map(|home| ("SHIVE_HOME", home));
        let surroundings = home.into_iter().chain([("SHIVE_RUN", run.to_string())]);
        match self {
            Program::Claude => {
                let env: Value = surroundings.map(|(name, value)| (name, Value::from(value))).collect();
                let servers = json!({ "mcpServers": { "shive": { "command": server, "env": env } } });
                let config = folder(run).join("mcp.json");
                std::fs::write(&config, servers.to_string())?;
                command.args("-p --output-format stream-json --verbose --permission-mode auto".split(' '));
                command.args(["--permission-prompts", "none", "--allowedTools", "mcp__shive"]);
                command.arg("--mcp-config").arg(config).args(["--model", &order.model.id]);
                if !order.effort.is_empty() {
                    command.args(["--effort", &order.effort]);
                }
            }
            Program::Codex => {
                command.args("exec --json --approve-for-me --skip-git-repo-check".split(' '));
                command.args(["-m", &order.model.id]);
                command.args(["-c", &format!("mcp_servers.shive.command='{server}'")]);
                for (name, value) in surroundings {
                    command.args(["-c", &format!("mcp_servers.shive.env.{name}='{value}'")]);
                }
                if !order.effort.is_empty() {
                    // Older versions refuse the option, newer ones complain about the key.
                    let knows =
                        ask(hidden(file).args(["exec", "--help"]), "").is_some_and(|help| help.contains("--effort"));
                    let (option, prefix) = if knows { ("--effort", "") } else { ("-c", "model_reasoning_effort=") };
                    command.args([option, &format!("{prefix}{}", order.effort)]);
                }
                command.arg("-");
            }
        }
        command.current_dir(&order.root);
        Ok(command)
    }
}

fn hidden(file: &Path) -> Command {
    let mut command = Command::new(file);
    command.creation_flags(NO_WINDOW);
    command
}

/// The numbers of its version, such as 0, 180 and 0 of `codex-cli 0.180.0-alpha.5`. Empty when it does not tell.
fn version(file: &Path) -> Vec<u32> {
    let answer = ask(hidden(file).arg("--version"), "").unwrap_or_default();
    let version = answer.split_whitespace().find(|word| word.starts_with(|c: char| c.is_ascii_digit()));
    let numbers = version.and_then(|version| version.split('-').next()).unwrap_or_default();
    numbers.split('.').map_while(|number| number.parse().ok()).collect()
}

/// Gives a program its input and returns what it says until it ends.
fn ask(command: &mut Command, input: &str) -> Option<String> {
    let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut answer = child.stdout.take()?;
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let mut text = Vec::new();
        let _ = answer.read_to_end(&mut text);
        let _ = sender.send(text);
    });
    let _ = writeln!(child.stdin.take()?, "{input}");
    let text = receiver.recv_timeout(PATIENCE);
    if text.is_err() {
        end(child.id());
    }
    let _ = child.wait();
    Some(String::from_utf8_lossy(&text.ok()?).into_owned())
}

fn claude_model(model: &Value) -> Option<Model> {
    Some(Model {
        id: model["resolvedModel"].as_str().or(model["value"].as_str())?.into(),
        name: model["displayName"].as_str()?.into(),
        efforts: texts(model["supportedEffortLevels"].as_array()),
    })
}

fn codex_model(model: &Value) -> Option<Model> {
    let efforts = model["supported_reasoning_levels"].as_array().into_iter().flatten();
    Some(Model {
        id: model["slug"].as_str()?.into(),
        name: model["display_name"].as_str()?.into(),
        efforts: efforts.filter_map(|level| level["effort"].as_str()).map(Into::into).collect(),
    })
}

fn texts(list: Option<&Vec<Value>>) -> Vec<String> {
    list.into_iter().flatten().filter_map(Value::as_str).map(Into::into).collect()
}

/// The newest model of every family, the strongest family first, and then the older ones in the
/// same order.
fn preferred(models: Vec<Model>) -> Vec<Model> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut ranked: Vec<(usize, usize, Model)> = Vec::new();
    for model in models {
        let name = model.name.to_lowercase();
        let rank = FAMILIES.iter().position(|family| name.split([' ', '-']).any(|word| word == *family));
        // A family that is not known here is one of its own, behind the known ones.
        let family = rank.map_or(name, |rank| FAMILIES[rank].into());
        let newer = seen.entry(family).or_default();
        ranked.push((*newer, rank.unwrap_or(FAMILIES.len()), model));
        *newer += 1;
    }
    ranked.sort_by_key(|(newer, rank, _)| (*newer, *rank));
    ranked.into_iter().map(|(.., model)| model).collect()
}

/// The form in which the board keeps the models.
pub fn write_models(models: &[Model]) -> String {
    let models = models.iter().map(|m| json!({ "id": m.id, "name": m.name, "efforts": m.efforts }));
    Value::from_iter(models).to_string()
}

pub fn read_models(text: &str) -> Vec<Model> {
    let Ok(Value::Array(models)) = serde_json::from_str(text) else { return Vec::new() };
    let model = |m: &Value| {
        let efforts = texts(m["efforts"].as_array());
        Some(Model { id: m["id"].as_str()?.into(), name: m["name"].as_str()?.into(), efforts })
    };
    models.iter().filter_map(model).collect()
}

/// The files with instructions for agents and the skills in the folder of a project. Each program
/// loads only those of its own maker by itself.
fn guides(root: &Path) -> (Vec<&'static str>, Vec<PathBuf>) {
    let instructions = ["AGENTS.md", "CLAUDE.md"].into_iter().filter(|name| root.join(name).is_file()).collect();
    let mut skills: BTreeMap<OsString, PathBuf> = BTreeMap::new();
    for place in [".claude", ".agents", ".codex"] {
        let folders = std::fs::read_dir(root.join(place).join("skills"));
        for folder in folders.into_iter().flatten().flatten() {
            let file = folder.path().join("SKILL.md");
            if file.is_file() {
                // The same skill may be there once for each program.
                skills.entry(folder.file_name()).or_insert(file);
            }
        }
    }
    (instructions, skills.into_values().collect())
}

fn prompt(order: &Order) -> String {
    let (instructions, skills) = guides(Path::new(&order.root));
    let mut out = format!(
        "The owner of the project in {} has delegated work to you from the board of Shive. Nobody reads this \
         conversation or can answer in it. Everything the owner has to know goes to the board, through the tools \
         of the MCP server `shive`.\n\n\
         1. Call `brief` first. The notes of the owner are binding. Work as in a conversation that the owner has \
         opened in this folder: all your instructions and skills count here too. ",
        order.root
    );
    if !instructions.is_empty() {
        out += &format!("Read {} in this folder, unless you have them already. ", instructions.join(" and "));
    }
    out += "Before each task look through your skills and those of the project, and follow every one that fits.\n";
    if order.tasks.is_empty() {
        out += "2. Add what the owner wants now, see below, to the board with `add_tasks`, in as few tasks as make sense. \
                Then do these tasks, one after the other, and no others.\n";
    } else {
        out += "2. Do these tasks, one after the other, and no others:\n";
        for task in &order.tasks {
            out += &format!("   - #{} {}\n", task.number, task.title);
        }
    }
    out += "3. For each of them: `start_task`, do it, check the result, `finish_task`. If one is already in progress, its \
            agent has left it: read it with `get_task`, tell your `worktree` with `update_task` and go on. If you need a \
            decision, use `ask_owner` and go on with the next task. Never wait for an answer here.\n\
            4. Other agents may work on this project at the same time. In a Git repository work in a worktree and on a \
            branch of your own, unless the instructions of the project say otherwise, and name the worktree in \
            `start_task`. Say in the summary where the result is. Do not touch what you did not make.\n\
            5. End with one or two sentences about what you have done.\n";
    let mut part = |title: &str, text: &str| {
        if !text.trim().is_empty() {
            out += &format!("\n=== {title} ===\n{}\n", text.trim());
        }
    };
    let skills: Vec<String> = skills.iter().map(|file| format!("- {}", file.display())).collect();
    part("Skills of the project, whose files say when to use them", &skills.join("\n"));
    part("What the owner wants now", &order.words);
    part("Notes of the owner that matter most this time", &order.notes.join("\n\n"));
    part("Instructions of the owner for this project", &order.instructions);
    out
}

/// What belongs to a run: what the program says, and while it works also its prompt.
fn folder(run: i64) -> PathBuf {
    board_path().with_file_name("runs").join(run.to_string())
}

fn log(run: i64) -> PathBuf {
    folder(run).join("conversation.jsonl")
}

/// Begins a conversation, which goes on also without Shive. The error is a reason for the owner.
pub fn start(store: &mut Store, order: &Order) -> Result<(), String> {
    let file = order.program.find().ok_or_else(|| order.program.command().to_owned())?;
    let tasks: Vec<i64> = order.tasks.iter().map(|task| task.id).collect();
    let run = store
        .add_run(order.project, order.program.command(), &order.model.name, &order.effort, &tasks)
        .map_err(|e| e.to_string())?;
    let started = begin(&file, order, run).map_err(|e| e.to_string());
    let noted = started.and_then(|process| match process {
        Some(process) => store.set_run_process(run, process).map_err(|e| e.to_string()),
        // It has ended already. What it said tells why, and the next look finds that.
        None => Ok(()),
    });
    if noted.is_err() {
        let _ = store.drop_run(run);
        let _ = std::fs::remove_dir_all(folder(run));
    }
    tidy(store);
    noted
}

fn begin(file: &Path, order: &Order, run: i64) -> std::io::Result<Option<Process>> {
    let folder = folder(run);
    std::fs::create_dir_all(&folder)?;
    let text = folder.join("prompt.md");
    std::fs::write(&text, prompt(order))?;
    let output = File::create(log(run))?;
    let child = order
        .program
        .conversation(file, order, run)?
        .stdin(File::open(text)?)
        .stderr(output.try_clone()?)
        .stdout(output)
        .spawn()?;
    Ok(Process::with_id(child.id()))
}

/// Ends a conversation with everything it has started.
pub fn stop(store: &Store, run: &Run) -> Result<(), String> {
    if let Some(process) = run.process.filter(|process| process.runs()) {
        end(process.id);
        let asked = Instant::now();
        while process.runs() {
            if asked.elapsed() > Duration::from_secs(3) {
                return Err(program_name(run).into());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    let words = Conversation::read(run.id).words;
    store.end_run(run.id, RunState::Stopped, &words).map_err(|e| e.to_string())?;
    put_away(run);
    Ok(())
}

fn end(process: u32) {
    let _ = hidden(Path::new("taskkill")).args(["/T", "/F", "/PID", &process.to_string()]).output();
}

pub fn program_name(run: &Run) -> &str {
    match Program::named(&run.agent) {
        Some(program) => program.name(),
        None => &run.agent,
    }
}

pub fn effort_name(run: &Run) -> String {
    Program::named(&run.agent).map_or_else(|| run.effort.clone(), |program| program.effort_name(&run.effort))
}

/// Takes the conversation of a run that has ended off the lists of its program, and removes what
/// only the program needed. Claude Code lists no conversation that another program has begun.
fn put_away(run: &Run) {
    let (run, codex) = (run.id, run.agent == Program::Codex.command());
    std::thread::spawn(move || {
        let begun = File::open(log(run)).ok().and_then(|file| {
            let mut head = String::new();
            let _ = file.take(64 * 1024).read_to_string(&mut head);
            let mut events = head.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok());
            events.find_map(|event| event["thread_id"].as_str().map(str::to_owned))
        });
        if let (true, Some(thread), Some(file)) = (codex, begun, Program::Codex.find()) {
            let _ = ask(hidden(&file).args(["archive", &thread]), "");
        }
        for file in ["prompt.md", "mcp.json"] {
            let _ = std::fs::remove_file(folder(run).join(file));
        }
    });
}

/// Removes the records of runs that are not listed any more.
pub fn tidy(store: &Store) {
    // First the folders: a run is on the board before it has one, so a new one is never taken for an old one.
    let folders = std::fs::read_dir(board_path().with_file_name("runs")).into_iter().flatten().flatten();
    let there: Vec<i64> = folders.filter_map(|folder| folder.file_name().to_str()?.parse().ok()).collect();
    let Ok(listed) = store.listed_runs() else { return };
    for run in there.into_iter().filter(|run| !listed.contains(run)) {
        let _ = std::fs::remove_dir_all(folder(run));
    }
}

/// What the events of a program say about a conversation so far.
#[derive(Default)]
struct Conversation {
    /// What the agent said or did last.
    words: String,
    /// Whether the last turn has worked, once it is over.
    worked: Option<bool>,
    /// The program has come as far as reporting events.
    began: bool,
}

impl Conversation {
    fn read(run: i64) -> Conversation {
        let mut text = Vec::new();
        if let Ok(mut file) = File::open(log(run)) {
            let size = file.seek(SeekFrom::End(0)).unwrap_or(0);
            let _ = file.seek(SeekFrom::Start(size.saturating_sub(TAIL)));
            let _ = file.read_to_end(&mut text);
        }
        // The first line of a part is cut.
        let mut now = Conversation { began: text.len() as u64 >= TAIL, ..Conversation::default() };
        for line in String::from_utf8_lossy(&text).lines().filter(|line| !line.trim().is_empty()) {
            match serde_json::from_str::<Value>(line) {
                Ok(event) => {
                    now.began = true;
                    now.take(&event);
                }
                // Reasons for not even starting are plain text. Later on it is only chatter.
                Err(_) if !now.began => now.say(line),
                Err(_) => {}
            }
        }
        now
    }

    fn say(&mut self, words: &str) {
        let line = one_line(words);
        if !line.is_empty() {
            self.words = line;
        }
    }

    fn take(&mut self, event: &Value) {
        match event["type"].as_str().unwrap_or_default() {
            "assistant" | "turn.started" => self.worked = None,
            "result" => self.worked = Some(event["is_error"] != true),
            "turn.completed" => self.worked = Some(true),
            "turn.failed" => self.worked = Some(false),
            _ => {}
        }
        parts(event).iter().for_each(|part| self.say(&part.text));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartKind {
    /// Markdown, as the agent wrote it.
    Words,
    /// The use of a tool, in one line.
    Tool,
    Failure,
}

/// One thing that an agent said or did.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub kind: PartKind,
    pub text: String,
}

/// What an event of either program tells people.
fn parts(event: &Value) -> Vec<Part> {
    let part = |kind, text: &Value| Part { kind, text: text.as_str().unwrap_or_default().trim().to_owned() };
    let tool = |name: &str, what: &str| {
        let text = if what.is_empty() { name.to_owned() } else { format!("{name}: {what}") };
        Part { kind: PartKind::Tool, text: one_line(&text) }
    };
    let item = &event["item"];
    let found = match event["type"].as_str().unwrap_or_default() {
        // Claude Code
        "assistant" => {
            let content = event["message"]["content"].as_array().into_iter().flatten();
            let told = content.filter_map(|content| match content["type"].as_str()? {
                "text" => Some(part(PartKind::Words, &content["text"])),
                "tool_use" => {
                    let keys = ["description", "file_path", "command", "pattern", "query", "url", "skill"];
                    let what = keys.into_iter().find_map(|key| content["input"][key].as_str());
                    // Those of MCP servers are called `mcp__server__tool`.
                    let name = content["name"].as_str()?.trim_start_matches("mcp__").replace("__", " ");
                    Some(tool(&name, what.unwrap_or_default()))
                }
                _ => None,
            });
            told.collect()
        }
        "result" if event["is_error"] == true => vec![part(PartKind::Failure, &event["result"])],
        "result" => vec![part(PartKind::Words, &event["result"])],
        // Codex
        "item.started" | "item.completed" => {
            let text = |key: &str| item[key].as_str().unwrap_or_default();
            match item["type"].as_str().unwrap_or_default() {
                "agent_message" => vec![part(PartKind::Words, &item["text"])],
                "command_execution" => vec![tool("Shell", bare_command(text("command")))],
                "mcp_tool_call" => vec![tool(&format!("{} {}", text("server"), text("tool")), "")],
                "web_search" => vec![tool("WebSearch", text("query"))],
                "file_change" => {
                    let changes = item["changes"].as_array().into_iter().flatten();
                    let files: Vec<&str> = changes.filter_map(|change| change["path"].as_str()).collect();
                    vec![tool("Edit", &files.join(", "))]
                }
                _ => Vec::new(),
            }
        }
        "turn.failed" => vec![part(PartKind::Failure, &event["error"]["message"])],
        "error" => vec![part(PartKind::Failure, &event["message"])],
        _ => Vec::new(),
    };
    found.into_iter().filter(|part| !part.text.is_empty()).collect()
}

/// A command of Codex without the shell around it, whose path would fill the line.
fn bare_command(command: &str) -> &str {
    let inner = command.split_once(" -Command ").map_or(command, |(_, inner)| inner.trim());
    let quoted = |mark: char| inner.strip_prefix(mark)?.strip_suffix(mark);
    quoted('"').or_else(|| quoted('\'')).unwrap_or(inner)
}

fn one_line(text: &str) -> String {
    // Enough words for the line, so that a script of many pages is not gone through.
    let line = text.split_whitespace().take(WORDS).collect::<Vec<_>>().join(" ");
    match line.char_indices().nth(WORDS) {
        Some((end, _)) => format!("{}…", line[..end].trim_end()),
        None => line,
    }
}

/// Reads the whole conversation of a run, and then what is added to it. Only what people see is
/// kept in memory, because the results of tools make a record many times longer.
pub struct Reader {
    run: i64,
    /// Up to where the record has been read.
    at: u64,
    /// The program has come as far as reporting events.
    began: bool,
    /// Tools of Codex that are at work. It reports them once more when they are done.
    started: HashSet<String>,
    /// What the agent said last. Claude Code repeats it as its result.
    said: String,
    looked: bool,
}

impl Reader {
    pub fn new(run: i64) -> Reader {
        Reader { run, at: 0, began: false, started: HashSet::new(), said: String::new(), looked: false }
    }

    /// What was added since the last look. The first one always has an answer, later ones only
    /// when there is something new.
    pub fn look(&mut self) -> Option<Vec<Part>> {
        let mut news = Vec::new();
        // Without a record there is nothing to tell.
        let _ = self.read(&mut news);
        let first = !std::mem::replace(&mut self.looked, true);
        (first || !news.is_empty()).then_some(news)
    }

    fn read(&mut self, news: &mut Vec<Part>) -> std::io::Result<()> {
        let mut file = BufReader::new(File::open(log(self.run))?);
        file.seek(SeekFrom::Start(self.at))?;
        let mut line = Vec::new();
        // The program may still be writing the last line.
        while file.read_until(b'\n', &mut line)? > 0 && line.ends_with(b"\n") {
            self.at += line.len() as u64;
            self.take(&line, news);
            line.clear();
        }
        Ok(())
    }

    fn take(&mut self, line: &[u8], news: &mut Vec<Part>) {
        // The results of tools, by far the longest lines, are not worth parsing.
        if line.starts_with(br#"{"type":"user""#) {
            return;
        }
        let Ok(event) = serde_json::from_slice::<Value>(line) else {
            // Reasons for not even starting are plain text. Later on it is only chatter.
            let text = String::from_utf8_lossy(line).trim().to_owned();
            if !self.began && !text.is_empty() {
                news.push(Part { kind: PartKind::Failure, text });
            }
            return;
        };
        self.began = true;
        let item = event["item"]["id"].as_str().unwrap_or_default();
        match event["type"].as_str() {
            // The words of a search and the text of a message are only there at the end.
            Some("item.started") if event["item"]["type"] == "web_search" => return,
            Some("item.started") if !parts(&event).is_empty() => {
                self.started.insert(item.into());
            }
            Some("item.completed") if self.started.remove(item) => return,
            _ => {}
        }
        let repeats = event["type"] == "result";
        for part in parts(&event) {
            if repeats && part.text == self.said {
                continue;
            }
            if part.kind == PartKind::Words {
                self.said.clone_from(&part.text);
            }
            news.push(part);
        }
    }
}

/// Follows the conversations that go on. Belongs to the storage thread.
#[derive(Default)]
pub struct Followed {
    runs: Vec<Run>,
    /// How long the record of a run was when it was read, and what the agent had said last.
    read: HashMap<i64, (u64, String)>,
}

impl Followed {
    /// The board may have got new runs.
    pub fn renew(&mut self, store: &Store) {
        self.runs = store.open_runs().unwrap_or_default();
        self.read.retain(|id, _| self.runs.iter().any(|run| run.id == *id));
    }

    /// Whether an agent has said something since the last look, and the runs that have just ended.
    pub fn look(&mut self, store: &Store) -> (bool, Vec<(Run, RunState, String)>) {
        let (mut news, mut ended) = (false, Vec::new());
        for run in &self.runs {
            // Asked first, so that nothing said before the end is missed.
            let over = !run.process.is_some_and(Process::runs);
            let length = File::open(log(run.id)).and_then(|mut file| file.seek(SeekFrom::End(0))).unwrap_or(0);
            if !over && self.read.get(&run.id).is_some_and(|(before, _)| *before == length) {
                continue;
            }
            let now = Conversation::read(run.id);
            if over {
                let state = if now.worked == Some(true) { RunState::Finished } else { RunState::Failed };
                // Another window may have been faster.
                if store.end_run(run.id, state, &now.words).unwrap_or(false) {
                    put_away(run);
                    ended.push((run.clone(), state, now.words));
                }
                news = true;
            } else {
                let before = self.read.insert(run.id, (length, now.words.clone()));
                news |= before.is_none_or(|(_, words)| words != now.words);
            }
        }
        (news, ended)
    }

    /// Adds to the runs of a project what their agents said last.
    pub fn complete(&self, runs: &mut [Run]) {
        for run in runs.iter_mut().filter(|run| run.state == RunState::Working) {
            run.words = self.read.get(&run.id).map(|(_, words)| words.clone()).unwrap_or_default();
        }
    }
}

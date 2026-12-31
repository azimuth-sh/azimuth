//! The command line. A wrong argument is anything the CLI does not know: a command, a flag, a
//! lane, or the id of a Check or a Requirement. Nothing is detected from the environment.

#[derive(Debug, PartialEq)]
pub enum Command {
    Run { lane: Lane, json: bool, all: bool },
    CheckRun { id: String, json: bool },
    CheckShow { id: String, json: bool },
    RequirementShow { id: String, json: bool },
    ReviewBrief { id: String, reviewer: Option<String>, json: bool },
    /// `agent` is the model and the effort, which a person does not give.
    ReviewRecord { id: String, reviewer: String, agent: Option<(String, String)> },
    Status { json: bool },
    Lint { json: bool, all: bool },
    ChangeDiff { target: Option<String>, json: bool },
    ChangePage { change: Option<String>, open: bool },
    StructureGuide { areas: Vec<String> },
    StructureUnits { json: bool },
    StructureFacts { json: bool },
    StructureLint { json: bool },
    SkillsInstall { harness: String },
    Init { model: Option<String> },
    Sync,
    ServeAdapter,
    Version,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lane {
    Local,
    Commit,
}

impl Lane {
    pub fn as_str(&self) -> &'static str {
        match self {
            Lane::Local => "local",
            Lane::Commit => "commit",
        }
    }
}

const USAGE: &str = "usage: azimuth <command>\n\
  run [--lane local|commit] [--all] [--json]  run the lane: plan and run what is owed\n\
  check run <id> [--json]         run one named Check\n\
  check show <id> [--json]        why is this Check in this state?\n\
  requirement show <id> [--json]  how does this Requirement stand?\n\
  review brief <id> [--reviewer <name>] [--json]  what does a round of this review read and judge?\n\
  review record <id> --reviewer <name> [--model <model> --effort <effort>]  record one round, its findings on standard input\n\
  status [--json]                 where does the project tree stand?\n\
  lint [--all] [--json]           is the description consistent with itself and with the code?\n\
  change diff [--target <ref>] [--json]  what did this change do to the model?\n\
  change page [--change <name>] [--open]  write the page of the change in progress\n\
  structure guide <area>...       what are the kinds and the rules of these areas?\n\
  structure units [--json]        which units do the graph builders report?\n\
  structure facts [--json]        which facts do the graph builders report?\n\
  structure lint [--json]         does the code keep the rules of the structure profiles?\n\
  skills install <claude|codex>   write the default process for an agent harness\n\
  init [--model <folder>]         start a project here, or join the project whose model is in <folder>\n\
  sync                            move records from the outbox into the store\n\
  command-adapter                 the adapter of marked executable files, which the core starts\n\
  --version                       print the version";

pub fn parse(args: &[String]) -> Result<Command, String> {
    if args == ["--version"] {
        return Ok(Command::Version);
    }
    if args == ["command-adapter"] {
        return Ok(Command::ServeAdapter);
    }
    let mut words: Vec<&str> = Vec::new();
    let mut json = false;
    let mut all = false;
    let mut model: Option<&str> = None;
    let mut lane: Option<&str> = None;
    let mut target: Option<&str> = None;
    let mut change: Option<&str> = None;
    let mut open = false;
    let mut reviewer: Option<&str> = None;
    let mut effort: Option<&str> = None;
    let mut rest = args.iter().map(String::as_str);
    while let Some(arg) = rest.next() {
        match arg {
            "--json" => json = true,
            "--all" => all = true,
            "--open" => open = true,
            "--reviewer" => reviewer = Some(rest.next().ok_or("`--reviewer` needs the name of a reviewer")?),
            "--effort" => effort = Some(rest.next().ok_or("`--effort` needs the effort of an agent")?),
            "--change" => change = Some(rest.next().ok_or("`--change` needs the name of a change folder")?),
            "--model" if words.starts_with(&["review", "record"]) => model = Some(rest.next().ok_or("`--model` needs the model of an agent")?),
            "--model" => model = Some(rest.next().ok_or("`--model` needs the folder of a checkout of the model repository")?),
            "--lane" => lane = Some(rest.next().ok_or("`--lane` needs the name of a lane")?),
            "--target" => target = Some(rest.next().ok_or("`--target` needs a ref to compare with")?),
            flag if flag.starts_with('-') => return Err(format!("unknown flag `{flag}`")),
            word => words.push(word),
        }
    }
    if (change.is_some() || open) && words != ["change", "page"] {
        return Err("`--change` and `--open` belong to `azimuth change page`".to_string());
    }
    if reviewer.is_some() && !matches!(words.as_slice(), ["review", "brief" | "record", _]) {
        return Err("`--reviewer` belongs to `azimuth review brief` and `azimuth review record`".to_string());
    }
    if effort.is_some() && !matches!(words.as_slice(), ["review", "record", _]) {
        return Err("`--effort` belongs to `azimuth review record`".to_string());
    }
    let command = match words.as_slice() {
        ["change", "page"] if json => return Err("`azimuth change page` writes a page, so it takes no `--json`".to_string()),
        ["change", "page"] => Command::ChangePage { change: change.map(str::to_string), open },
        ["change", "diff"] if lane.is_none() => return Ok(Command::ChangeDiff { target: target.map(str::to_string), json }),
        ["run"] if target.is_none() && model.is_none() => {
            let lane = match lane {
                None | Some("local") => Lane::Local,
                Some("commit") => Lane::Commit,
                Some(other) => return Err(format!("unknown lane `{other}`")),
            };
            if all && lane == Lane::Commit {
                return Err("`azimuth run --lane commit --all` is a wrong argument: `--all` belongs to the local lane, because the commit lane judges one repository".to_string());
            }
            return Ok(Command::Run { lane, json, all });
        }
        ["check", "run", id] => Command::CheckRun { id: id.to_string(), json },
        ["check", "run"] => return Err("`azimuth check run` needs the id of one Check. `azimuth run` runs the lane".to_string()),
        ["check", "show", id] => Command::CheckShow { id: id.to_string(), json },
        ["requirement", "show", id] => Command::RequirementShow { id: id.to_string(), json },
        ["status"] => Command::Status { json },
        ["review", "brief", id] => Command::ReviewBrief { id: id.to_string(), reviewer: reviewer.map(str::to_string), json },
        ["review", "brief"] => return Err("`azimuth review brief` needs the id of one Requirement".to_string()),
        ["review", "record", _] if json => return Err("`azimuth review record` prints no document, so it takes no `--json`".to_string()),
        ["review", "record", id] if !all && lane.is_none() && target.is_none() => {
            let Some(reviewer) = reviewer.filter(|name| !name.trim().is_empty()) else {
                return Err("`azimuth review record` needs `--reviewer <name>`".to_string());
            };
            let agent = match (model, effort) {
                (Some(model), Some(effort)) => Some((model.to_string(), effort.to_string())),
                (None, None) => None,
                _ => return Err("an agent gives both `--model` and `--effort`, and a person neither".to_string()),
            };
            return Ok(Command::ReviewRecord { id: id.to_string(), reviewer: reviewer.to_string(), agent });
        }
        ["review", "record"] => return Err("`azimuth review record` needs the id of one Requirement".to_string()),
        ["lint"] if model.is_none() => return Ok(Command::Lint { json, all }),
        ["sync"] if json => return Err("`azimuth sync` prints no document, so it takes no `--json`".to_string()),
        ["structure", "guide", ..] if json => return Err("`azimuth structure guide` prints no document, so it takes no `--json`".to_string()),
        ["structure", "guide"] => return Err("`azimuth structure guide` needs the name of one area or more".to_string()),
        ["structure", "guide", areas @ ..] => Command::StructureGuide { areas: areas.iter().map(|area| area.to_string()).collect() },
        ["structure", "units"] => Command::StructureUnits { json },
        ["structure", "facts"] => Command::StructureFacts { json },
        ["structure", "lint"] => Command::StructureLint { json },
        ["skills", "install", harness] if !json => Command::SkillsInstall { harness: harness.to_string() },
        ["skills", "install"] => return Err("`azimuth skills install` needs the name of a harness: `claude` or `codex`".to_string()),
        ["init"] if !json && !all => return Ok(Command::Init { model: model.map(str::to_string) }),
        ["sync"] => Command::Sync,
        [] => return Err("no command given".to_string()),
        _ => return Err(format!("unknown command `azimuth {}`", words.join(" "))),
    };
    if all {
        return Err("`--all` belongs to `azimuth run` and `azimuth lint`".to_string());
    }
    if model.is_some() {
        return Err("`--model` belongs to `azimuth init` and `azimuth review record`".to_string());
    }
    if lane.is_some() {
        return Err("`--lane` belongs to `azimuth run`".to_string());
    }
    if target.is_some() {
        return Err("`--target` belongs to `azimuth change diff`".to_string());
    }
    Ok(command)
}

pub fn usage() -> &'static str {
    USAGE
}

//! The Azimuth core CLI.

mod canonical;
mod change;
mod checkouts;
mod cli;
mod clock;
mod commands;
mod contexts;
mod digest;
mod expression;
mod fingerprint;
mod git;
mod graph;
mod harness;
mod launch;
mod links;
mod lint;
mod markers;
mod model;
mod output;
mod planted;
mod project;
mod proposals;
mod reading;
mod repository;
mod result;
mod review;
mod runners;
mod skills;
mod source;
mod state;
mod store;
mod structure;
mod survey;
mod tree;
mod verdicts;
mod views;
mod workspace;

use cli::Command;
use commands::run::Selection;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    if let Err(error) = launch::install_stop_handlers() {
        eprintln!("azimuth: install stop handlers: {error}");
        std::process::exit(output::status::COULD_NOT);
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let status = match cli::parse(&args) {
        Ok(command) => dispatch(command),
        Err(message) => {
            eprintln!("azimuth: {message}\n{}", cli::usage());
            output::status::COULD_NOT
        }
    };
    launch::exit_if_stopped();
    std::process::exit(status);
}

fn dispatch(command: Command) -> i32 {
    match command {
        Command::ServeAdapter => commands::command_adapter::run(),
        Command::Run { lane, json, all } => commands::run::run(Selection::Lane(lane), json, all),
        Command::CheckRun { id, json } => commands::run::run(Selection::One(id), json, false),
        Command::CheckShow { id, json } => commands::show::check(&id, json),
        Command::RequirementShow { id, json } => commands::show::requirement(&id, json),
        Command::Status { json } => commands::status::run(json),
        Command::ReviewBrief { id, reviewer, json } => commands::review::brief(&id, reviewer.as_deref(), json),
        Command::ReviewRecord { id, reviewer, agent } => {
            let (model, effort) = agent.unzip();
            commands::review::record(&id, review::record::Reviewer { name: reviewer, model, effort })
        }
        Command::Lint { json, all } => commands::lint::run(json, all),
        Command::ChangeDiff { target, json } => commands::change::run(target, json),
        Command::ChangePage { change, open } => commands::page::run(change, open),
        Command::StructureGuide { areas } => commands::structure::guide(&areas),
        Command::StructureUnits { json } => commands::structure::units(json),
        Command::StructureFacts { json } => commands::structure::facts(json),
        Command::StructureLint { json } => commands::structure::lint(json),
        Command::SkillsInstall { harness } => commands::skills::install(&harness),
        Command::Init { model } => commands::init::run(model),
        Command::Sync => commands::sync::run(),
        Command::Version => {
            println!("{VERSION}");
            output::status::FINE
        }
    }
}

//! A round of a review: the input that `azimuth review record` reads, the record of the format
//! `review-1` that it writes, and the round read back.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::watch;
use super::Watched;
use crate::clock;
use crate::digest::file_digest;
use crate::output;
use crate::result::ACTOR;

pub const FORMAT: &str = "review-1";
const KIND: &str = "requirement";
const QUESTIONS: [&str; 6] = ["roots", "choices", "extra", "scenarios", "checks", "focus"];
const ISSUE: &str = "issue";

/// Who records a round. An agent has a model and an effort, and a person has neither.
#[derive(Clone, Debug)]
pub struct Reviewer {
    pub name: String,
    pub model: Option<String>,
    pub effort: Option<String>,
}

#[derive(Default)]
pub struct Input {
    /// The issues and remarks, numbered as they stand in the input.
    findings: Vec<Value>,
    /// The question of each `focus` entry, with its answer.
    pub answers: Vec<(String, String)>,
    pub additions: Vec<String>,
}

impl Input {
    pub fn read(text: &str) -> Result<Input, String> {
        let entries: Vec<Value> = serde_json::from_str(text).map_err(|error| format!("standard input holds no JSON list: {error}"))?;
        let mut input = Input::default();
        for (position, entry) in entries.iter().enumerate() {
            input.add(entry).map_err(|fault| format!("entry {} of the input {fault}", position + 1))?;
        }
        Ok(input)
    }

    fn add(&mut self, entry: &Value) -> Result<(), String> {
        let text = |field: &str| {
            entry[field]
                .as_str()
                .filter(|text| !text.trim().is_empty())
                .map(str::to_string)
                .ok_or_else(|| format!("needs a text in `{field}`"))
        };
        match entry["kind"].as_str() {
            Some(kind @ (ISSUE | "remark")) => {
                let question = text("question")?;
                if !QUESTIONS.contains(&question.as_str()) {
                    return Err(format!("has the question `{question}`, which is none of {}", QUESTIONS.join(", ")));
                }
                let files = entry["files"]
                    .as_array()
                    .filter(|files| !files.is_empty() && files.iter().all(Value::is_string))
                    .ok_or("needs a list of paths in `files`")?;
                let mut finding = json!({
                    "number": self.findings.len() + 1,
                    "kind": kind,
                    "question": question,
                    "files": files,
                    "text": text("text")?,
                });
                match &entry["line"] {
                    Value::Null => {}
                    line => finding["line"] = line.as_u64().ok_or("has a `line` that is no line number")?.into(),
                }
                if !entry["rule"].is_null() {
                    finding["rule"] = text("rule")?.into();
                }
                self.findings.push(finding);
            }
            Some("focus") => self.answers.push((text("question")?, text("answer")?)),
            Some("addition") => self.additions.push(text("line")?),
            _ => return Err("has no `kind` of `issue`, `remark`, `focus` or `addition`".to_string()),
        }
        Ok(())
    }

    pub fn outcome(&self) -> &'static str {
        if self.findings.iter().any(|finding| finding["kind"] == ISSUE) {
            "issues"
        } else {
            "accepted"
        }
    }
}

pub fn new_record(
    requirement: &str,
    reviewer: &Reviewer,
    number: usize,
    digests: &[(&str, String)],
    watched: &Watched,
    commit: Option<&str>,
    input: &Input,
) -> Value {
    let mut who = json!({ "name": reviewer.name });
    output::set_present(&mut who, "model", reviewer.model.clone());
    output::set_present(&mut who, "effort", reviewer.effort.clone());
    let parts: serde_json::Map<String, Value> = digests.iter().map(|(part, digest)| (part.to_string(), digest.clone().into())).collect();
    let mut body = json!({
        "kind": KIND,
        "reviewer": who,
        "round": number,
        "outcome": input.outcome(),
        "parts": parts,
    });
    output::set_present(&mut body, "commit", commit);
    let lists = [
        ("read", watched.ids.iter().map(|(path, id)| json!({ "path": path, "id": file_digest(id) })).collect::<Vec<_>>()),
        ("answers", input.answers.iter().map(|(question, answer)| json!({ "question": question, "answer": answer })).collect()),
        ("additions", input.additions.iter().map(|line| json!(line.trim())).collect()),
        ("findings", input.findings.clone()),
    ];
    for (field, entries) in lists {
        if !entries.is_empty() {
            body[field] = entries.into();
        }
    }
    json!({
        "format": FORMAT,
        "actor": ACTOR,
        "at": clock::now(),
        "subjects": [{ "kind": KIND, "name": requirement, "digest": watch::combined(digests) }],
        "body": body,
    })
}

/// A round read back from a record.
#[derive(Clone, Debug)]
pub struct Round {
    pub file_name: String,
    pub requirement: String,
    pub at: String,
    pub reviewer: Reviewer,
    pub number: u64,
    /// The digest of all parts.
    pub digest: String,
    pub parts: BTreeMap<String, String>,
    /// The `file-1` id of each file the round read.
    pub read: BTreeMap<String, String>,
}

impl Round {
    /// The round a record holds, or `None` when the record is not a `review-1` of a Requirement
    /// that this version can read.
    pub fn from_record(file_name: &str, record: &Value) -> Option<Round> {
        if record["format"] != FORMAT {
            return None;
        }
        let subject = record["subjects"].as_array().filter(|subjects| subjects.len() == 1)?.first()?;
        if subject["kind"] != KIND {
            return None;
        }
        let body = &record["body"];
        let text = |value: &Value| value.as_str().map(str::to_string);
        Some(Round {
            file_name: file_name.to_string(),
            requirement: text(&subject["name"])?,
            at: text(&record["at"])?,
            reviewer: Reviewer {
                name: text(&body["reviewer"]["name"])?,
                model: text(&body["reviewer"]["model"]),
                effort: text(&body["reviewer"]["effort"]),
            },
            number: body["round"].as_u64()?,
            digest: text(&subject["digest"])?,
            parts: body["parts"].as_object()?.iter().filter_map(|(part, digest)| Some((part.clone(), text(digest)?))).collect(),
            read: body["read"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|entry| Some((text(&entry["path"])?, text(&entry["id"])?)))
                .collect(),
        })
    }
}

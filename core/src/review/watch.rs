//! `watch-1`: the digest of each part of a review, and of all its parts together.

use serde_json::Value;

use super::{Holds, Units, Watched};
use crate::canonical::canonical_json;
use crate::digest::{sha256_hex, WATCH_SCHEME};

fn written(bytes: &[u8]) -> String {
    format!("{WATCH_SCHEME}:{}", sha256_hex(bytes))
}

/// The digest of each part, in the order of the parts.
pub fn digests(watched: &Watched) -> Vec<(&'static str, String)> {
    watched.parts().into_iter().map(|(name, holds)| (name, written(&bytes_of(watched, name, holds)))).collect()
}

/// The digest of all parts.
pub fn combined(digests: &[(&str, String)]) -> String {
    let lines: String = digests.iter().map(|(part, digest)| format!("{part} {digest}\n")).collect();
    written(lines.as_bytes())
}

fn bytes_of(watched: &Watched, name: &str, holds: Holds) -> Vec<u8> {
    let mut bytes = format!("{name}\n").into_bytes();
    let line = |bytes: &mut Vec<u8>, text: &str| {
        bytes.extend_from_slice(text.as_bytes());
        bytes.push(b'\n');
    };
    // A file holds several units, so the files alone do not show that a unit joined or left.
    let units = |bytes: &mut Vec<u8>, units: &Units| {
        for (area, unit) in units.keys() {
            line(bytes, &format!("{area} {unit}"));
        }
    };
    let files = |bytes: &mut Vec<u8>, files: Vec<&String>| {
        let mut files = files;
        files.sort();
        files.dedup();
        for file in files {
            line(bytes, &format!("{} {file}", watched.ids.get(file).map_or("", String::as_str)));
        }
    };
    match holds {
        Holds::Sections(sections) => {
            for section in sections {
                bytes.extend_from_slice(&section.bytes);
            }
        }
        Holds::Owned(owned, loose) => {
            units(&mut bytes, owned);
            files(&mut bytes, owned.values().flatten().chain(loose).collect());
        }
        Holds::Membership(found) => units(&mut bytes, found),
        Holds::Units(found) => {
            units(&mut bytes, found);
            files(&mut bytes, found.values().flatten().collect());
        }
        Holds::Searches(searches) => {
            for entry in searches.iter().flat_map(|searched| &searched.result) {
                match entry {
                    Value::String(text) => line(&mut bytes, text),
                    row => line(&mut bytes, &canonical_json(row).unwrap_or_else(|_| row.to_string())),
                }
            }
        }
        Holds::Files(held) => files(&mut bytes, held.iter().collect()),
    }
    bytes
}

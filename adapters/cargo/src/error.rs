/// A reason the adapter could not write a report, which makes the launch crashed.
#[derive(Debug)]
pub struct AdapterError(pub String);

impl std::fmt::Display for AdapterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

pub fn error(message: impl Into<String>) -> AdapterError {
    AdapterError(message.into())
}

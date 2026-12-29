//! Stand-ins for an HTTP client and a browser page. No test sends anything through them.

use http::Method;

pub struct Client;

impl Client {
    pub fn get(&self, _url: impl AsRef<str>) {}

    pub fn post(&self, _url: impl AsRef<str>) {}

    pub fn put(&self, _url: impl AsRef<str>) {}

    pub fn delete(&self, _url: impl AsRef<str>) {}

    pub fn request(&self, _method: Method, _url: impl AsRef<str>) {}
}

/// A client that only the finder of a base picks out.
pub struct Session;

impl Session {
    pub fn get(&self, _url: impl AsRef<str>) {}
}

pub struct Page;

impl Page {
    pub fn lands_at(&self, _url: &str) {}

    pub fn wait_for_url(&self, _url: &str) {}

    pub fn url_matches(&self, _pattern: &str) {}
}

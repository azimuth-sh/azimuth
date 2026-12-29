fn limit() -> u64 {
    1
}

fn main() {
    let mut routes = Vec::new();
    for endpoint in api::endpoints() {
        endpoint.register(&mut routes);
    }
    assert!(limit() > 0);
}

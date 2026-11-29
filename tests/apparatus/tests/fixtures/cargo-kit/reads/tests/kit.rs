/// Check: kit-reads-under-a-condition
#[test]
fn writes_what_a_component_reports() {
    let folder = std::path::PathBuf::from(std::env::var("AZIMUTH_READS").expect("AZIMUTH_READS is not set"));
    let context = std::env::var("AZIMUTH_CONTEXT").expect("AZIMUTH_CONTEXT is not set");
    for phase in ["built", "disposing"] {
        let read = format!(
            r#"{{"name":"api","phase":"{phase}","report":{{"format":1,"component":"api","applying":"possible","context":{context:?}}}}}"#
        );
        std::fs::write(folder.join(format!("api-{phase}.json")), read).unwrap();
    }
}

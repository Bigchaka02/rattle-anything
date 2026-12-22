// Classify each response three ways without repeating the request.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .timeout(std::time::Duration::from_secs(5))
        .build()?;
    for url in std::env::args().skip(1) {
        let sent = client.get(url).send();
        let raw = sent.is_ok();
        let response = sent?;
        let status = response.status();
        let checked = response.error_for_status().is_ok();
        println!(
            "{} {raw} {checked} {}",
            status.as_u16(),
            status.is_success()
        );
    }
    Ok(())
}

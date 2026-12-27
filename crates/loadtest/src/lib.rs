use anyhow::{Result, ensure};
use goose::{config::GooseConfiguration, prelude::*};

const PATHS: [&str; 5] = ["/", "/posts/axum-state", "/tags/rust", "/rss.xml", "/healthz"];
const SMOKE_SECONDS: usize = 30;

async fn read_blog(user: &mut GooseUser) -> TransactionResult {
    for path in PATHS {
        user.get(path).await?;
    }
    Ok(())
}

fn config(port: u16, report: String) -> GooseConfiguration {
    let mut config = GooseConfiguration::default();
    config.host = format!("http://127.0.0.1:{port}");
    config.users = Some(2);
    config.run_time = format!("{SMOKE_SECONDS}s");
    config.quiet = 1;
    config.throttle_requests = 10;
    config.no_telnet = true;
    config.no_websocket = true;
    config.report_file = vec![report];
    config
}

pub async fn smoke(port: u16, report: String) -> Result<()> {
    let metrics = GooseAttack::initialize_with_config(config(port, report))?
        .register_scenario(scenario!("Read blog").register_transaction(transaction!(read_blog)))
        .execute()
        .await?;

    ensure!(metrics.duration >= SMOKE_SECONDS, "smoke stopped early");
    for path in PATHS {
        let counts = metrics.requests.get(&format!("GET {path}"));
        ensure!(
            counts.is_some_and(|r| r.success_count > 0 && r.fail_count == 0),
            "missing or failed smoke requests for {path}"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn smoke_is_bounded_and_local() {
        let config = super::config(8080, "report.html".into());
        assert_eq!(config.host, "http://127.0.0.1:8080");
        assert_eq!(config.run_time, "30s");
        assert!(config.no_telnet && config.no_websocket);
        assert!(config.throttle_requests > 0);
    }
}

use std::env::VarError;

/// Name of the build-time variable that holds the shared Discord Application ID.
/// It is never committed: release builds get it from a CI secret.
const CLIENT_ID_VAR: &str = "DISCORD_CLIENT_ID";

/// Git-ignored file at the repository root where a developer keeps their own
/// test Application ID. Used only when the environment variable is not set.
const LOCAL_ENV_FILE: &str = "../.env";

/// Reads `DISCORD_CLIENT_ID=<value>` from the local env file, if there is one.
/// Blank values and the `<your application id>` placeholder count as not set.
fn client_id_from_local_env() -> Option<String> {
    let content = std::fs::read_to_string(LOCAL_ENV_FILE).ok()?;
    content.lines().find_map(|line| {
        let (key, value) = line.trim().split_once('=')?;
        if key.trim() != CLIENT_ID_VAR {
            return None;
        }
        let value = value.trim().trim_matches('"').trim_matches('\'').trim();
        (!value.is_empty() && !value.starts_with('<')).then(|| value.to_string())
    })
}

fn parse_client_id(raw: &str) -> u64 {
    match raw.trim().parse::<u64>() {
        Ok(id) if id > 0 => id,
        // The value is never printed: it is a developer credential.
        _ => panic!("{CLIENT_ID_VAR} must be a positive integer"),
    }
}

fn main() {
    println!("cargo:rerun-if-env-changed={CLIENT_ID_VAR}");
    println!("cargo:rerun-if-changed={LOCAL_ENV_FILE}");

    let client_id = match std::env::var(CLIENT_ID_VAR) {
        Ok(raw) if !raw.is_empty() => Some(parse_client_id(&raw)),
        Ok(_) | Err(VarError::NotPresent) => {
            client_id_from_local_env().map(|raw| parse_client_id(&raw))
        }
        Err(VarError::NotUnicode(_)) => panic!("{CLIENT_ID_VAR} must be a positive integer"),
    };
    if client_id.is_none() {
        println!(
            "cargo:warning={CLIENT_ID_VAR} is not set (environment or .env): the app will build but not connect to Discord"
        );
    }
    println!(
        "cargo:rustc-env=BRP_DISCORD_CLIENT_ID={}",
        client_id.unwrap_or(0)
    );

    tauri_build::build()
}

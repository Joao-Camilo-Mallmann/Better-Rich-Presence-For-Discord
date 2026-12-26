//! The Discord Application ID this app publishes with.

/// Sentinel meaning an app/rule uses the selected shared Application ID.
pub const DEFAULT_CLIENT_ID: u64 = 0;

/// Application ID supplied by this build, if configured.
pub const BUILT_IN_CLIENT_ID: u64 = parse_client_id(env!("BRP_DISCORD_CLIENT_ID"));

const fn parse_client_id(raw: &str) -> u64 {
    let bytes = raw.as_bytes();
    let mut value = 0u64;
    let mut i = 0;
    while i < bytes.len() {
        let digit = bytes[i];
        if digit < b'0' || digit > b'9' {
            return 0;
        }
        value = match value.checked_mul(10) {
            Some(v) => match v.checked_add((digit - b'0') as u64) {
                Some(v) => v,
                None => return 0,
            },
            None => return 0,
        };
        i += 1;
    }
    value
}

/// Parse a user-owned Discord Application ID (17–20 decimal digits).
pub fn parse_discord_application_id(value: &str) -> Option<u64> {
    let value = value.trim();
    if !(17..=20).contains(&value.len()) || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    value.parse::<u64>().ok().filter(|id| *id != 0)
}

/// Resolve the shared ID selected by the user, falling back to this build's ID.
pub fn effective_discord_application_id(use_custom: bool, custom_id: &str) -> u64 {
    if use_custom {
        parse_discord_application_id(custom_id).unwrap_or(DEFAULT_CLIENT_ID)
    } else {
        BUILT_IN_CLIENT_ID
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_client_id_reads_decimal_ids() {
        let valid_id = "1".repeat(20);
        let expected = valid_id.parse::<u64>().unwrap();
        assert_eq!(parse_client_id(&valid_id), expected);
        assert_eq!(parse_client_id("0"), 0);
        assert_eq!(parse_client_id(&u64::MAX.to_string()), u64::MAX);
    }

    #[test]
    fn parse_client_id_rejects_malformed_values() {
        let overflow = format!("{}0", u64::MAX);
        for invalid in ["12a4", "-1", ""] {
            assert_eq!(parse_client_id(invalid), 0);
        }
        assert_eq!(parse_client_id(&overflow), 0);
    }

    #[test]
    fn discord_application_id_parser_accepts_valid_ids() {
        let valid_id = "1".repeat(20);
        let expected = valid_id.parse::<u64>().unwrap();
        assert_eq!(parse_discord_application_id(&valid_id), Some(expected));
        assert_eq!(
            effective_discord_application_id(false, &valid_id),
            BUILT_IN_CLIENT_ID
        );
        assert_eq!(effective_discord_application_id(true, &valid_id), expected);
        assert_eq!(
            effective_discord_application_id(true, ""),
            DEFAULT_CLIENT_ID
        );
    }

    #[test]
    fn discord_application_id_parser_rejects_invalid_ids() {
        let too_short = "1".repeat(16);
        let too_long = "1".repeat(21);
        for invalid in ["", "0", "123", "-"] {
            assert_eq!(parse_discord_application_id(invalid), None);
        }
        assert_eq!(parse_discord_application_id(&too_short), None);
        assert_eq!(parse_discord_application_id(&too_long), None);
    }
}

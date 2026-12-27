//! The Discord Application ID this app publishes with.

/// Application ID supplied by this build, if configured.
pub const BUILT_IN_CLIENT_ID: Option<u64> = parse_client_id(env!("BRP_DISCORD_CLIENT_ID"));

/// Whether a presence goes to the application this build ships with, which has
/// no images of its own.
pub fn is_built_in(client_id: Option<u64>) -> bool {
    client_id.is_some() && client_id == BUILT_IN_CLIENT_ID
}

/// Reads a decimal ID at compile time; anything else, and `0`, is no ID.
const fn parse_client_id(raw: &str) -> Option<u64> {
    let bytes = raw.as_bytes();
    let mut value = 0u64;
    let mut i = 0;
    while i < bytes.len() {
        let digit = bytes[i];
        if digit < b'0' || digit > b'9' {
            return None;
        }
        value = match value.checked_mul(10) {
            Some(v) => match v.checked_add((digit - b'0') as u64) {
                Some(v) => v,
                None => return None,
            },
            None => return None,
        };
        i += 1;
    }
    if value == 0 {
        None
    } else {
        Some(value)
    }
}

/// Parse a user-owned Discord Application ID (17–20 decimal digits).
pub fn parse_discord_application_id(value: &str) -> Option<u64> {
    let value = value.trim();
    if !(17..=20).contains(&value.len()) || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    value.parse::<u64>().ok().filter(|id| *id != 0)
}

/// Whether the user's own ID is used. Only a development build offers that; a
/// released one ignores a choice that an earlier build saved.
pub fn uses_custom_id(is_development: bool, use_custom: bool) -> bool {
    is_development && use_custom
}

/// The ID for apps without their own: the user's when they chose to use it,
/// else this build's. `None` when there is none to connect with.
pub fn effective_discord_application_id(use_custom: bool, custom_id: &str) -> Option<u64> {
    if use_custom {
        parse_discord_application_id(custom_id)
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
        assert_eq!(parse_client_id(&valid_id), Some(expected));
        assert_eq!(parse_client_id("0"), None);
        assert_eq!(parse_client_id(&u64::MAX.to_string()), Some(u64::MAX));
    }

    #[test]
    fn parse_client_id_rejects_malformed_values() {
        let overflow = format!("{}0", u64::MAX);
        for invalid in ["12a4", "-1", ""] {
            assert_eq!(parse_client_id(invalid), None);
        }
        assert_eq!(parse_client_id(&overflow), None);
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
        assert_eq!(
            effective_discord_application_id(true, &valid_id),
            Some(expected)
        );
        assert_eq!(effective_discord_application_id(true, ""), None);
    }

    #[test]
    fn only_a_development_build_uses_the_users_own_id() {
        let own_id = "1".repeat(20);
        let saved = |is_development, id: &str| {
            effective_discord_application_id(uses_custom_id(is_development, true), id)
        };
        assert!(saved(true, &own_id) == own_id.parse().ok());
        assert!(!uses_custom_id(true, false));
        // Not `assert_eq!`, which would print the ID of this build.
        assert!(saved(false, &own_id) == BUILT_IN_CLIENT_ID);
        assert!(saved(false, "12a") == BUILT_IN_CLIENT_ID);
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

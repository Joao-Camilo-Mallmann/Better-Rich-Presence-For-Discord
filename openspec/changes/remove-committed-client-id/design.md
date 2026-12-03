## Context

`DEFAULT_CLIENT_ID` is a `u64` constant used by the engine and the IPC thread. `apps.json` is embedded with `include_str!` and every entry repeats the same ID.

## Decisions

- **Build-time environment variable, not a runtime config file.** The released app must work with no setup, so the ID is baked into release binaries from a CI secret. `build.rs` reads `DISCORD_CLIENT_ID`, checks it is a positive integer (a malformed value fails the build), and emits `BRP_DISCORD_CLIENT_ID` (`0` when unset) plus `rerun-if-env-changed`. `types.rs` parses it with a `const fn`, so `DEFAULT_CLIENT_ID` stays a `u64` constant and call sites do not change.
- **Unset ID is allowed.** Contributors without a Discord application can still build, run tests, and use the UI. The IPC thread logs one error, starts no client, and ignores commands until `Disconnect`. A catalog `client_id` of `0` or an unparsable one falls back to the shared ID.
- **Optional `client_id` in the catalog.** Removing the field from all entries is simpler than replacing it with a placeholder. `AppEntry.client_id` becomes `Option<String>`; a missing or unparsable value falls back to `DEFAULT_CLIENT_ID`, as an unparsable value already did.
- **Release guard.** A workflow step fails when the secret is empty, so a release can never ship without an ID.

## Risks

- Git history still contains the ID. Rewriting history is a separate, destructive decision left to the maintainer.

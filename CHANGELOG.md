# Changelog

## [0.7.0]

### Added
- `--twg` (alias `--atlassian`): Atlassian's Teamwork Graph CLI with its agent skills and telemetry off. `~/.config/twg` is mounted under `--cloud ro|full`, and `ro` allows read commands only. Images are rebuilt, because the entrypoint changed ([here-1038](https://github.com/paxel/claude-here/issues/61)).
- `--runtime kata` (or `runtime = "kata"`) runs the session in a Kata Containers microVM with its own kernel, on native Linux only. claude_here refuses to start when `/dev/kvm` or Kata is missing ([here-1040](https://github.com/paxel/claude-here/issues/63)).
- Phone line between sessions: every session has a random phone number, and a bot can call another session's number. In interactive sessions the call rings; otherwise the bot reads it with `phone_inbox` ([here-1041](https://github.com/paxel/claude-here/issues/64)).
- `--secrets proxy` (or `secrets = "proxy"`) keeps Claude's token, `GH_TOKEN` and `TWG_TOKEN` in a sidecar, on Linux. The session holds placeholders, and only requests to the hosts that need a token are decrypted to add it ([here-1039](https://github.com/paxel/claude-here/issues/62)).

### Changed
- The documentation moved from the README to a site at [paxel.github.io/claude-here](https://paxel.github.io/claude-here/), one version per release, with a Start, a Guide and a Reference section ([here-1042](https://github.com/paxel/claude-here/issues/66)).
- Each session's `/tmp` lives under `~/.cache/claude_here/tmp/` on disk instead of the host's `/tmp`, so it no longer takes RAM where `/tmp` is a tmpfs ([here-1037](https://github.com/paxel/claude-here/issues/59)).

### Security
- The azure layer installs python-semver 3.1.3, which fixes a ReDoS (GHSA-3qgw-g8j9-rcg4); `--azure` images are rebuilt.

### Internal
- 22 Rust crates to their newest compatible releases, the fuzz crate's lockfile likewise ([here-1036](https://github.com/paxel/claude-here/issues/57)).
- Workflow actions: paxel/gates v1.4.0 → v1.4.1, ossf/scorecard-action v2.5.0 → v2.6.0, github/codeql-action v4.39.3 → v4.39.5 ([here-1036](https://github.com/paxel/claude-here/issues/57)).

---

Historical changes have been moved to [OLDER_CHANGES.md](OLDER_CHANGES.md).

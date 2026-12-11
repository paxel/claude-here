# Changelog

## [1.0.0]

### Fixed
- The Claude Code layer build retries `claude install` when it times out on a slow network, instead of failing ([here-1055](https://github.com/paxel/claude-here/issues/86)).
- A skipped `--ssh` says when `SSH_AUTH_SOCK` points to a socket that does not exist, instead of claiming it is not set ([here-1016](https://github.com/paxel/claude-here/issues/24)).

---

Historical changes have been moved to [OLDER_CHANGES.md](OLDER_CHANGES.md).

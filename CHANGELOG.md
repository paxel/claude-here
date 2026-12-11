# Changelog

## [1.0.0]

### Added
- `--phone-dispatcher[=NAME]` lists a session on the phone dispatcher, so its bot can look up other listed sessions by name with `phone_directory` instead of being given their numbers ([here-1057](https://github.com/paxel/claude-here/issues/89)).

### Fixed
- The Claude Code layer build retries `claude install` when it times out on a slow network, instead of failing ([here-1055](https://github.com/paxel/claude-here/issues/86)).
- A skipped `--ssh` says when `SSH_AUTH_SOCK` points to a socket that does not exist, instead of claiming it is not set ([here-1016](https://github.com/paxel/claude-here/issues/24)).
- A bot reads its phone number from the line every time instead of repeating an old one after the session moved to a new container, and answers calls as your requests by proxy instead of waiting for your permission ([here-1052](https://github.com/paxel/claude-here/issues/82)).

---

Historical changes have been moved to [OLDER_CHANGES.md](OLDER_CHANGES.md).

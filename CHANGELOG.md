# Changelog

## [0.9.0]

### Added
- `--phone-channels` (or `phone_channels = true`) makes phone calls ring, also for a bot that sits idle: Claude Code is started with its own `--dangerously-load-development-channels server:phone` and shows its warning; your own channels in that flag are kept. It implies `--phone`; without it the hooks carry the calls ([here-1049](https://github.com/paxel/claude-here/issues/75)).

### Fixed
- A phone call is no longer lost when a hook or `phone_inbox` cannot hand it over: it moves to `inbox/seen/` only after it reached the conversation, and stays waiting otherwise ([here-1048](https://github.com/paxel/claude-here/issues/74)).

---

Historical changes have been moved to [OLDER_CHANGES.md](OLDER_CHANGES.md).

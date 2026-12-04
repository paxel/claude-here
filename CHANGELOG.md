# Changelog

## [0.8.0]

### Changed
- The phone line is opt-in: `--phone` or `phone = true` gives a session its number, and without it no phone server runs. Calls no longer ring, so Claude Code is no longer started with `--dangerously-load-development-channels`; the bot reads calls with `phone_inbox` ([here-1043](https://github.com/paxel/claude-here/issues/68)).

---

Historical changes have been moved to [OLDER_CHANGES.md](OLDER_CHANGES.md).

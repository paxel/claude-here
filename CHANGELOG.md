# Changelog

## [0.9.0]

### Fixed
- A phone call is no longer lost when a hook or `phone_inbox` cannot hand it over: it moves to `inbox/seen/` only after it reached the conversation, and stays waiting otherwise ([here-1048](https://github.com/paxel/claude-here/issues/74)).

---

Historical changes have been moved to [OLDER_CHANGES.md](OLDER_CHANGES.md).

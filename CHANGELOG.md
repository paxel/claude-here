# Changelog

## [0.8.0]

### Added
- Phone calls reach the bot without polling: waiting calls are added to the next prompt you send, and a bot that is about to stop answers them first ([here-1045](https://github.com/paxel/claude-here/issues/70)).

### Changed
- The phone line is opt-in: `--phone` or `phone = true` gives a session its number, and without it no phone server runs. Calls no longer ring, so Claude Code is no longer started with `--dangerously-load-development-channels` ([here-1043](https://github.com/paxel/claude-here/issues/68)).
- A session sees only its own project's transcripts, prompt history, file history, pastes, shell snapshots and session environments; they live under `~/.config/claude_here/state/<project>/`. Settings, skills, plugins and the token stay shared. On a project's first run its transcripts move there and its prompt history is copied ([here-1046](https://github.com/paxel/claude-here/issues/71)).

### Fixed
- Calls are no longer lost when the phone server restarts or a `-p` run ends: a call stays in the inbox on disk until it has been shown, then moves to `inbox/seen/` ([here-1044](https://github.com/paxel/claude-here/issues/69)).

---

Historical changes have been moved to [OLDER_CHANGES.md](OLDER_CHANGES.md).

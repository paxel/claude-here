# Changelog

## [0.10.0]

### Added
- `jdk = 25` (or `--jdk 25`) picks the jvm toolchain's JDK: 21 (default), 25 or 27 ([here-1053](https://github.com/paxel/claude-here/issues/83)).

### Changed
- The jvm toolchain installs Eclipse Temurin instead of GraalVM CE ([here-1053](https://github.com/paxel/claude-here/issues/83)).
- The jvm toolchain's Gradle is 9.9.3 instead of 8.14, so it runs on JDK 25 and 27 ([here-1053](https://github.com/paxel/claude-here/issues/83)).
- The first start after the update rebuilds every image once ([here-1053](https://github.com/paxel/claude-here/issues/83)).

### Removed
- GraalVM's `native-image` is no longer in the jvm toolchain ([here-1053](https://github.com/paxel/claude-here/issues/83)).

### Fixed
- A changed or removed company CA (`[tls] ca`) no longer stays baked into the rebuilt images ([here-1054](https://github.com/paxel/claude-here/issues/85)).

### Security
- serde_json 1.0.157 and, in the python toolchain, filelock 4.4.1 fix published advisories.

---

Historical changes have been moved to [OLDER_CHANGES.md](OLDER_CHANGES.md).

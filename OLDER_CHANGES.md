# Older changes

## [1.0.0] - 2026-12-12

### Added
- `--phone-dispatcher[=NAME]` lists a session on the phone dispatcher, so its bot can look up other listed sessions by name with `phone_directory` instead of being given their numbers ([here-1057](https://github.com/paxel/claude-here/issues/89)).

### Fixed
- The Claude Code layer build retries `claude install` when it times out on a slow network, instead of failing ([here-1055](https://github.com/paxel/claude-here/issues/86)).
- A skipped `--ssh` says when `SSH_AUTH_SOCK` points to a socket that does not exist, instead of claiming it is not set ([here-1016](https://github.com/paxel/claude-here/issues/24)).
- A bot reads its phone number from the line every time instead of repeating an old one after the session moved to a new container, and answers calls as your requests by proxy instead of waiting for your permission ([here-1052](https://github.com/paxel/claude-here/issues/82)).

## [0.10.0] - 2026-12-09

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

## [0.9.1] - 2026-12-05

### Added
- A phone call wakes a bot that sits idle, also without channels: a background Stop hook waits for calls and starts a turn with them ([here-1051](https://github.com/paxel/claude-here/issues/78)).

## [0.9.0] - 2026-12-04

### Added
- `--phone-channels` (or `phone_channels = true`) makes phone calls ring, also for a bot that sits idle: Claude Code is started with its own `--dangerously-load-development-channels server:phone` and shows its warning; your own channels in that flag are kept. It implies `--phone`; without it the hooks carry the calls ([here-1049](https://github.com/paxel/claude-here/issues/75)).

### Fixed
- A phone call is no longer lost when a hook or `phone_inbox` cannot hand it over: it moves to `inbox/seen/` only after it reached the conversation, and stays waiting otherwise ([here-1048](https://github.com/paxel/claude-here/issues/74)).

## [0.8.0] - 2026-12-04

### Added
- Phone calls reach the bot without polling: waiting calls are added to the next prompt you send, and a bot that is about to stop answers them first ([here-1045](https://github.com/paxel/claude-here/issues/70)).

### Changed
- The phone line is opt-in: `--phone` or `phone = true` gives a session its number, and without it no phone server runs. Calls no longer ring, so Claude Code is no longer started with `--dangerously-load-development-channels` ([here-1043](https://github.com/paxel/claude-here/issues/68)).
- A session sees only its own project's transcripts, prompt history, file history, pastes, shell snapshots and session environments; they live under `~/.config/claude_here/state/<project>/`. Settings, skills, plugins and the token stay shared. On a project's first run its transcripts move there and its prompt history is copied ([here-1046](https://github.com/paxel/claude-here/issues/71)).

### Fixed
- Calls are no longer lost when the phone server restarts or a `-p` run ends: a call stays in the inbox on disk until it has been shown, then moves to `inbox/seen/` ([here-1044](https://github.com/paxel/claude-here/issues/69)).

## [0.7.0] - 2026-12-04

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

## [0.6.1] - 2026-11-21

* Every release file carries a CycloneDX SBOM of the source and a Sigstore bundle
  `claude_here-<version>-provenance.sigstore.json`, which replaces
  `claude_here-<version>.intoto.jsonl`; the provenance is signed by gates' shared workflow
  ([here-1033](https://github.com/paxel/claude-here/issues/51)).
* The azure toolchain image installs paramiko 5.0.0.
* The image builds and `install.sh` download only over HTTPS and refuse a redirect to plain
  HTTP ([here-1032](https://github.com/paxel/claude-here/issues/50)). `images/` changed, so
  every image is rebuilt once on first start.

## [0.6.0] - 2026-11-20

* Network recording is off by default; `net_capture = true` or the new `--net-log` turns it on ([here-1018](https://github.com/paxel/claude-here/issues/27)).
* Ending a recorded session no longer waits for the network summary: `net last`, `show`, `top` and `grep` build it from the capture the first time they need it. `images/` changed, so every image is rebuilt once on first start ([here-1019](https://github.com/paxel/claude-here/issues/28)).
* `net last` and `net show` print one row per host, the busiest 20, and count the plain HTTP requests; `--all` shows every host and lists the requests ([here-1020](https://github.com/paxel/claude-here/issues/29)).
* `--resume`, `-r`, `--continue` and `-c` in a project without an earlier conversation start a fresh session with a note instead of finding nothing to resume ([here-1021](https://github.com/paxel/claude-here/issues/30)).
* Toolchain images install only locked, hash-checked packages: pip and npm tools come from lockfiles, and uv, rustup, Claude Code and NodeSource's key are checked by sha256 instead of piping an install script into a shell. `images/` changed, so every image is rebuilt once on first start ([here-1023](https://github.com/paxel/claude-here/issues/32)).
* The container's `/tmp` is a private directory under the host's `/tmp` (`/tmp/claude_here-<uid>/<session>`), deleted when the session ends, instead of a tmpfs that filled RAM ([here-1025](https://github.com/paxel/claude-here/issues/39)).
* Containers are limited to 8g of memory by default; `--memory none` or `memory = "none"` removes the limit ([here-1026](https://github.com/paxel/claude-here/issues/40)).
* A memory limit no longer allows the same amount of swap on top; the container stops at the limit ([here-1027](https://github.com/paxel/claude-here/issues/41)).
* Internal: unit tests drive docker, git and the terminal paths through a fake `docker`, temp directories and seams, aiming at 80% line coverage ([here-1022](https://github.com/paxel/claude-here/issues/31)).

## [0.5.0] - 2026-11-14

* Release archives and `install.sh` carry signed SLSA build provenance; `gh attestation verify <file> --repo paxel/claude-here` checks a download ([here-1014](https://github.com/paxel/claude-here/issues/22)).
* The base image starts from a fixed Debian `trixie-slim` digest and upgrades its packages while building, so `update --base` still brings Debian's security fixes. `images/` changed, so every image is rebuilt once on first start ([here-1013](https://github.com/paxel/claude-here/issues/21)).
* Internal: the Rust toolchain is pinned to 1.100.0 ([here-1000](https://github.com/paxel/claude-here/issues/6)).
* Internal: tests, integration tests and the dependency audit run as separate CI jobs on every pull request ([here-1001](https://github.com/paxel/claude-here/issues/7)); the audit also fails on unsound, unmaintained and yanked crates, and rustix is 1.1.6 ([here-1012](https://github.com/paxel/claude-here/issues/20)).
* Internal: a Quality workflow checks formatting, clippy and a coverage floor ([here-1002](https://github.com/paxel/claude-here/issues/8)); SonarQube Cloud analyses main ([here-1003](https://github.com/paxel/claude-here/issues/9)); the network report views have unit tests ([here-1011](https://github.com/paxel/claude-here/issues/19)).
* Internal: CodeQL ([here-1004](https://github.com/paxel/claude-here/issues/10)), OpenSSF Scorecard ([here-1005](https://github.com/paxel/claude-here/issues/11)) and fuzzing of the parsers ([here-1015](https://github.com/paxel/claude-here/issues/23)).
* Internal: Dependabot for cargo, GitHub Actions and the base image ([here-1006](https://github.com/paxel/claude-here/issues/12)); actions pinned to commit SHAs with read-only tokens ([here-1007](https://github.com/paxel/claude-here/issues/13)).
* Internal: a security policy with private vulnerability reporting ([here-1008](https://github.com/paxel/claude-here/issues/14)), status badges ([here-1009](https://github.com/paxel/claude-here/issues/15)) and a protected main branch ([here-1010](https://github.com/paxel/claude-here/issues/16)).

## [0.4.2] - 2026-11-14

* `--python` builds again; the layer's check for the pyright language server failed with current pyright releases. `images/` changed, so the python layer is rebuilt once on first start.
* With `--cloud ro`, read-only calls are no longer denied because of a flag value: `kubectl --context ctx -n ns get ns`, `kubectl config view -o yaml`, `helm -n ns list` and `aws ec2 describe-instances --output json` now go through. `images/` changed, so every image is rebuilt once on first start.
* With `--docker`, testcontainers reaches the containers it starts without any configuration: `TESTCONTAINERS_HOST_OVERRIDE=localhost` is exported next to `TESTCONTAINERS_RYUK_DISABLED=true`.

## [0.4.1] - 2026-10-28

* Image builds trust the company CA from `[tls] ca`: the first build, `--rebuild` and `update` now work behind a TLS-intercepting proxy. The CA is part of the base image, so changing it rebuilds the chain. `images/` changed, so every image is rebuilt once on first start.
* A CA file with several certificates is imported into the JVM's `cacerts` completely; before, only the first certificate was.

## [0.4.0] - 2026-10-17

* Every release now publishes the Homebrew formula to `paxel/homebrew-tap`, so `brew tap paxel/tap && brew install claude-here` works on macOS, Linux and inside WSL and `brew upgrade` follows new releases.

## [0.3.0] - 2026-10-17

* `--docker` (alias `--podman`) toolchain: rootless podman inside the sandbox with the `docker` CLI shim and a Docker API socket started by the entrypoint, so testcontainers (`DOCKER_HOST` set, Ryuk disabled as testcontainers documents for rootless podman), `docker build` and `docker run` work without any host daemon being reachable. Nested containers run as the sandbox user in a user namespace and share the sandbox's allowlist, capture and limits. While the toolchain is on, `no-new-privileges` is dropped (the layer strips every setuid bit in the image, fails its build if one is left, and gives `newuidmap`/`newgidmap` file capabilities instead) Docker's default seccomp profile is replaced by the same profile plus the namespace and mount syscalls podman needs, and neither Docker's default AppArmor profile (it denies `mount`) nor its `/proc` masks (a nested container cannot mount its own `/proc` behind them) are applied; the system prompt says so. `/dev/net/tun` is passed through for the nested containers' network (pasta). Image storage is a named volume per project (`claude_here-containers-<sha8>`): new `claude_here volumes [--rm] [--all]`, and `uninstall` removes them. Needs kernel 5.11+. Under the allowlist, Docker Hub, `ghcr.io` and `quay.io` are allowed (ADR 0010).
* A chain of nearly every toolchain now gets a hashed tag instead of exceeding docker's 128-character limit; shorter chains keep their readable tags.
* `[tls] ca = "<pem>"` / `--ca <pem>`: a company CA trusted by every client in the container. The PEM goes into the system bundle at session start and the clients with their own root store are pointed at it: Node and Claude Code (`NODE_EXTRA_CA_CERTS`), `pip`/`requests`/`az` (`REQUESTS_CA_BUNDLE`, `PIP_CERT`), `uv` (`UV_NATIVE_TLS`), `aws` (`AWS_CA_BUNDLE`), `gcloud` (`CLOUDSDK_CORE_CUSTOM_CA_CERTS_FILE`), the JDK (`keytool` import into `cacerts`). `[tls] truststore` stays for a pre-built JKS and wins for the JVM when both are set (ADR 0009). `images/entrypoint.sh` changed, so every image is rebuilt once on first start.
* Weekly dependency vulnerability check (`cargo audit` against the RustSec advisory database) as a GitHub Actions workflow, also runnable on demand. It fails only on a known vulnerability; unmaintained or yanked crates are reported but do not fail it.

## [0.2.0] - 2026-09-25

* Claude Code moved out of the base image into its own last layer (`images/claude.dockerfile`), above the toolchains and the user and project layers. A new Claude release rebuilds that one layer, in seconds, instead of the whole chain. Image files changed, so every image is rebuilt once on first start, and the image a session runs gains a `-claude` suffix. The existing tags stay in use as intermediate layers; `docker image prune` reclaims the space of the replaced content afterwards.
* Claude Code release detection: the newest version of the configured channel is read from `downloads.claude.ai` at most once a day after a session and cached in `~/.config/claude_here/claude-version.json`. A newer version is offered at the next interactive start (`[y/N]`, asked again until accepted; one hint line without a terminal). An accepted version is picked up by every image on its next start without another question; new images get the accepted version. `claude_version = "stable"` follows the stable channel, a version number pins it and switches the check off; `update_check = false` switches off both checks.
* `claude_here update` fetches the newest Claude Code, accepts it and rebuilds only the Claude layer, reporting the version that was actually in the image before and after. It takes the toolchain flags of a run (`update --node`), so it updates the image that run uses. `update --base` also refreshes the OS packages of the base with `--no-cache --pull`.
* Fixed: after `update`, images of other toolchain combinations (for example a `--node` run) kept the old Claude Code because the rebuilt base kept its hash. A layer's hash now includes the image id of its parent, so a rebuilt base or toolchain makes every image above it rebuild on its next start. Under `--no-build` such an image now fails instead of running on the old base.
* `--save` no longer lists a toolchain twice when it is already in the config.

## [0.1.0] - 2026-09-19

Initial release.

* `claude_here` / `claude_yolo`: run Claude Code in a project-scoped Docker sandbox.
* Git modes `ro` (kernel-enforced read-only `.git`), `commit` (git shim allowlist) and `full`.
* Long-lived token auth via `claude setup-token`, persistent container `~/.claude` seeded from the host.
* Explicit mounts, environment allowlist, host cache mounts for Maven/Gradle/Cargo, JVM trust store wiring.
* Composable toolchains instead of image variants: `rust`, `jvm`, `dart`, `node`, `python`, `go`, `cpp`, `uv`, `android`, `docs`, `k8s`, `terraform`, `aws`, `gcloud`, `azure`, each its own layer in a fixed build order, with its own host caches, language server and egress domains; `android` implies `jvm`, `python` implies `node` and `uv`. `--image` now only selects a custom local image. `claude_here toolchains` lists them. Existing configs keep loading: `node = true`, `uv = true` and `image = "base"|"rust"|"jvm"` are translated into toolchains and reported as obsolete at start.
* Language servers ship with their toolchain (rust-analyzer, jdtls, pyright, gopls, clangd, typescript-language-server, dart), so Claude Code's LSP tool works in the sandbox.
* `graphviz` added to the base image (changes the base hash; rebuild on first run).
* Refreshed toolchain versions: Maven 3.9.16 (3.9.9 had left the Apache CDN, so the CDN-first download always fell back to the archive), Kotlin 2.4.20, Go 1.27.1, kubectl 1.37.0, kustomize 5.8.1, Terraform 1.16.3, pandoc 3.11, typst 0.15.1, PlantUML 1.2026.8. Held back on purpose, with the reason recorded next to each pin: Helm 3.x (4.x changes CLI behaviour), Gradle 8.x (9 removed deprecations; projects use their own wrapper), GraalVM 21.0.2 (CE stopped publishing `jdk-21.0.x` tags), Node 22 (LTS into 2027).
* README install section rewritten per platform: Linux, macOS and WSL2, including the WSL pitfalls (WSL1 cannot work, the project must live in the WSL filesystem because `/mnt/c` carries no uid/gid and the image bakes uid/gid).
* Toolchain layers are ordered most-expensive-first, so adding a cheap toolchain no longer rebuilds the expensive ones below it (a docker layer's cache key includes everything beneath it). `dart` is at the bottom, the single-binary cloud tools at the top; dependencies still outrank cost. Chain tags change accordingly, so existing images are rebuilt once.
* Faster image builds: apt lists/archives, pip, npm and the Go module and build caches live in BuildKit cache mounts (the tool sets `DOCKER_BUILDKIT=1`); Flutter and the Android SDK are installed as the sandbox user instead of being `chown -R`'d afterwards, which no longer duplicates the whole tree into a second layer; Maven comes from the Apache CDN with the archive as fallback; `gopls` can be pinned with `GOPLS_VERSION`; the jvm smoke tests moved into the step that installs each tool.
* `claude_here update` no longer rebuilds the whole base: only the Claude Code install step is invalidated (`CLAUDE_REFRESH`), so apt and the toolchain downloads survive.
* Image builds survive transient network failures: every download retries (`curl --retry 5 --retry-all-errors`, apt `Acquire::Retries`, the Flutter clone up to three times), downloads land in a file before being unpacked instead of being piped into tar, and the jvm layer is one step per tool so a failure costs one step rather than the whole layer.
* Global and per-project user Dockerfile layers, hash-based rebuilds, `update`.
* Bundled skills (`ro` handover, diagram render-and-look loop, network self-triage) and a generated plugin declaring the language servers of the enabled toolchains, synced into the container home by the entrypoint on every start.
* Claude can read the network summaries of earlier sessions of the same project under `~/.claude_here/net/`; captures stay host-side, and both the capture output and the summary view are per-session directories, so concurrent runs cannot see or clear each other.
* Network modes `full` (default) and `allowlist`: in `allowlist` a dnsmasq-fed ipset plus iptables restricts egress to the hosts the enabled toolchains declare and `net_allow` adds; nothing is intercepted, so TLS is untouched. Adds `NET_ADMIN` to the root phase only in that mode.
* Cloud modes `none` (default, no credentials mounted), `ro` (verb-allowlisting shims for kubectl/helm/terraform/aws/gcloud/az) and `full`, published to `/etc/claude_here/cloud_mode` by the root phase; `~/.kube`, `~/.aws`, `~/.config/gcloud` and `~/.azure` are mounted read-only when the matching toolchain is enabled. `claude_yolo --cloud full` needs `--i-know`.
* MCP servers are opt-in per project (`mcp = [...]` / `--mcp NAME`); `mcpServers` is no longer seeded from the host `.claude.json`.
* Per-session network capture inside the container with `tshark` summaries; `net last|show|top|grep|shark|list|prune`.
* TOML configuration (global < project < CLI), `config show|set|path`, `--save`.
* Update check for the tool itself: the GitHub release API is consulted at most once a day *after* a session, the answer is cached, and the next interactive start offers to install it with the command matching the install method, then restarts with the original arguments. Off with `update_check = false` or `CLAUDE_HERE_NO_UPDATE_CHECK=1`; never prompts without a terminal.
* `init`, `build`, `completions` (fish/bash/zsh, installed for fish by `init`), `uninstall`.
* Release workflow producing Linux (musl) and macOS tarballs, `install.sh`, Homebrew formula template.

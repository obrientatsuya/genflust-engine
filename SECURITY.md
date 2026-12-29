# Security Policy

## Supported versions

Genflust Engine is pre-1.0. Security fixes land on `main` and in the latest
`v0.x` release only.

| Version | Supported |
|---|---|
| 0.1.x (latest) | Yes |
| older / pre-release tags | No |

## Reporting a vulnerability

Do **not** open a public issue for a vulnerability. Report it privately through
GitHub's private vulnerability reporting:

1. Open the repository's **Security** tab.
2. Choose **Report a vulnerability**.
3. Describe the impact, the affected command or crate, and a minimal reproduction
   (project files, exact command, observed vs expected behavior).

You can expect an initial acknowledgement within 7 days. This is a small,
maintainer-run project, so fixes are handled on a best-effort basis; we will keep
you informed while a fix and an advisory are prepared and will credit reporters
who wish to be named.

## Scope

In scope:

- The `engine` binary and the workspace crates (`crates/`).
- Sandbox escapes or policy bypasses in Luau scripts, plugins, `.pak` loading or
  the MCP server (including path traversal and permission `fs = none|project`).
- Remote-triggered crashes, memory-safety issues or denial of service in the
  `net` feature (transport, STUN/ICE/TURN, DHT, relay).
- Secret or credential leaks in the release pipeline or generated artifacts.

Out of scope:

- Issues that require a malicious local user with the same OS account.
- Bugs in third-party dependencies with no exploitable path through this project
  (report them upstream, and open a normal issue if the engine should bump them).
- The `studies/` crates, which are research prototypes and not shipped.
- Findings that only affect unsupported platforms.

## Safe harbor

Good-faith research on your own projects and accounts is welcome. Avoid degrading
other users' service, excessive traffic against shared infrastructure (STUN/TURN
servers), and publishing details before a fix is available.

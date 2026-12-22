# Security policy

Studio Ultra processes untrusted media, projects, interchange files, fonts and presets,
and provides CLI, control-channel and MCP automation. Security reports about those
inputs, automation boundaries, dependencies or release artifacts are welcome.

## Reporting a vulnerability

Please report it privately. Do not open a public issue.

1. Open the **Security** tab of this repository.
2. Choose **Report a vulnerability**.
3. Say what is affected, how to reproduce it, and what an attacker could gain.

If you cannot use GitHub, email [info@ryvont.com](mailto:info@ryvont.com) with the subject
"Security: Studio Ultra". We reply within seven days.

A useful report includes the Studio Ultra version or commit, operating system and
architecture, affected component, impact, reproduction steps, and any workaround.
Remove personal paths, credentials and unrelated project content from logs. Please allow
us time to fix a problem before disclosing exploitable details.

A useful report includes the Studio Ultra version or commit, operating system and
architecture, affected component, impact, reproduction steps, and any workaround.
For media or project parsing problems, describe the file format, size, cryptographic
hash and whether the sample is synthetic or privately owned. Remove personal paths,
credentials and unrelated project content from logs, and share a malicious sample
only through the private report, never in a public issue.

## Regression samples

A regression fixture must be minimized, legally redistributable, free of private
content, and documented with the expected safe failure. Follow [AGENTS.md](AGENTS.md)
for clean-room implementation, asset attribution and the no-crash rules. Large media
fixtures belong in the project's approved corpus workflow rather than ordinary PRs.

Ordinary feature requests, editing problems and usage questions should use the
normal issue forms or community help channel.

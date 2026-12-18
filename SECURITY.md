# Security

## Supported versions

Only the newest release gets fixes. WispShot updates itself (Settings > General > *Check for updates*), so
please update before reporting.

## Reporting a vulnerability

Please do not open a public issue for a security problem. Report it privately on GitHub instead:
**Security > Report a vulnerability** on <https://github.com/WispShot/wispshot/security>.

Include the WispShot version, your Windows version, and the steps that show the problem. You should get an answer
within a week. Once a fix is released, the report is published with credit to you, unless you prefer otherwise.

## How releases are built

Every release is built from this repository by GitHub Actions. The release page lists the SHA-256 of each file in
`SHA256SUMS.txt`, and each file carries a build attestation you can check with
`gh attestation verify <file> -R WispShot/wispshot`. The built-in updater checks the SHA-256 before it installs
anything.

# Security

## What to know

Feeling Rusty? has no login. It edits files in the challenge workspaces and runs cargo on the code in them, which means it runs whatever code is there. So it only listens on this machine (127.0.0.1) by default. If you make it reachable from other machines, with `--host 0.0.0.0`, the container image or the Helm chart, put authentication in front of it and only do that on a network you trust.

## Supported versions

Fixes go into the newest 0.1.x release. The `0.1` image tag and the newest chart version follow it, so upgrade to pick them up.

## Reporting a vulnerability

Please report it privately through GitHub's private vulnerability reporting: open the repository's **Security** tab and choose **Report a vulnerability**. Don't open a public issue for it. If you don't see **Report a vulnerability**, open an issue that only asks for a private contact, with no details, and you'll be contacted.

Include what you found, how to reproduce it, and which version or commit you tested. Replies come through the same report.

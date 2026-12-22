# Security policy

## Supported versions

Security fixes go into the latest release. Upgrade with `cargo install rust-anything` or
`npm i -g rust-anything` before reporting, in case it is already fixed.

| Version | Supported |
| --- | --- |
| Latest release (5.x) | Yes |
| Older major versions | No |

## Reporting a vulnerability

Please report it privately, not in a public issue: use
[Report a vulnerability](https://github.com/erkamyaman/rust-anything/security/advisories/new) on
the repository's Security tab, or email [hello@rustanything.ai](mailto:hello@rustanything.ai).

Include what you found, how to reproduce it, which version and platform you used, and what an
attacker could do with it. You'll get a reply within a few days, and you'll hear when a fix is out.
If you'd like credit in the release notes, say how you want to be named.

## What counts

rust-anything runs your code on purpose. `record`, `diff`, `app record` and `app replay` execute
the original app and the Rust port to compare them, so running them on an untrusted repository is
like running that repository yourself. That alone is not a vulnerability.

A passing gate means no difference was found on the inputs that were tried. The port runs in the
same process as the check, so the rules against cheating ports catch shortcuts and are not a
sandbox. `gate --base` is as strong as the branch protection around the workflow file and the
place the accepted digest comes from: keep the digest in a repository variable and put `.github/`
under a code owner's review.

`canary` samples the recording, so a port that looks up only a few calls can be missed, and it does
not stop a port that reads `cases.jsonl` in the crate folder. Only plain text, numbers and booleans
are changed: a unit whose functions return only lists, objects or errors, or that only has classes,
gets the check skipped, and the gate can still pass.

The MCP refusal of `force` and `accept_*`, the baseline kept by `go` and the variables hidden from
the gate in the Action are guards against a mistaken or overeager agent. They are not isolation:
code of the port and agents with a shell run with your permissions.

These are in scope:

- Code that rust-anything generates (bindings, drivers, front doors) with memory-unsafe or
  undefined behavior that the port didn't ask for.
- Reading or writing files outside the project, the crate and the system temp folder.
- A crafted recording (`cases.jsonl`, `rust/app-cases/`) that makes rust-anything run commands it
  wasn't told to run.
- The release pipeline: the published binaries, the npm package or the crates.io crate not
  matching the tagged source.
- The MCP server doing more than the tool call asked for.

## Disclosure

Once a fix is released, the advisory is published with credit to the reporter, unless they prefer
otherwise.

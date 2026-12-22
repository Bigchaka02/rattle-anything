# Security policy

## Supported versions

The latest commit on the default branch. Rattle itself is an unmaintained research preview that Anthropic hasn't had audited, so report a compiler or library bug as its own README says, not here.

## Reporting a vulnerability

Use [Report a vulnerability](https://github.com/Bigchaka02/rattle-anything/security/advisories/new) on the repository's Security tab, not a public issue. Say what you found, how to reproduce it, your version and platform, and what an attacker could do. If upstream [rust-anything](https://github.com/erkamyaman/rust-anything) has the same problem, please report it there too.

## What counts

rattle-anything runs your code on purpose. `record`, `diff`, `app record` and `app replay` execute
the original app and the port to compare them, so running them on an untrusted repository is
like running that repository yourself. That alone is not a vulnerability.

Rattle links a library that other languages load without its proofs, and its README says that even
safe code can corrupt memory in such a build. So a port that Rattle compiled may be less safe than
one that rustc compiled. Don't give one untrusted input.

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

- Code that rattle-anything generates (bindings, drivers, front doors) with memory-unsafe or
  undefined behavior that the port didn't ask for.
- Reading or writing files outside the project, the crate and the system temp folder.
- A crafted recording (`cases.jsonl`, `rust/app-cases/`) that makes rattle-anything run commands it
  wasn't told to run.
- The join of Rattle's machine code to the bindings' library (`src/rattle.rs`): memory that crosses
  it wrongly, or a build that says Rattle when rustc compiled the port.
- The MCP server doing more than the tool call asked for.

## Disclosure

Once a fix is released, the advisory is published with credit to the reporter, unless they prefer
otherwise.

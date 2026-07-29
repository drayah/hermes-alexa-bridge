# Development Guidelines

## Purpose

Build a secure, self-hosted Rust bridge from Amazon Alexa to Hermes Agent as a focused learning project and community integration.

## Architecture

Follow the clean-architecture dependency rule:

```text
Domain <- Application <- Infrastructure
                    ^
                  app.rs
```

- Domain is provider-independent.
- Application owns use cases and port traits.
- Infrastructure owns Axum, Amazon wire formats/security, Hermes transport, and persistence.
- `app.rs` wires concrete dependencies.
- Keep handlers thin and application outputs transport-independent.
- Scale structure to behavior; do not create abstractions without a real seam.

Run `python3 scripts/check_dependencies.py` to enforce inward dependencies.

## Security

- Treat every public request as hostile.
- Preserve raw bytes for signature verification.
- Verify signature, timestamp, Skill ID, and Alexa user ID before any Hermes call.
- Rejected requests must cause zero downstream calls.
- Never expose the Hermes dashboard or generic API.
- Never log secrets, signed payloads, private speech, or full agent responses.
- No privileged voice actions without a separate authenticated approval channel.

## Rust conventions

- No `unwrap()` or `expect()` in production paths.
- Prefer newtypes, enums, immutability, iterators, and exhaustive matching.
- Use `thiserror` for typed errors and `?` for propagation.
- Add a port only for an external, replaceable, nondeterministic, or side-effecting boundary.
- Tests may use `expect()` for fixture assumptions.

## Workflow

Never commit directly to `main` after the initial repository bootstrap. Use a focused branch and pull request.

Before opening a PR:

```bash
python3 scripts/check_dependencies.py
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

Security-sensitive changes include request verification, identity checks, networking, Hermes permissions, deployment, and logging. They require explicit human review and must not auto-merge.

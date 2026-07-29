# Hermes Alexa Bridge

A secure, self-hosted Rust bridge between Amazon Alexa devices and [Hermes Agent](https://github.com/NousResearch/hermes-agent).

> **Status:** pre-alpha scaffold. The service currently exposes only a loopback health endpoint. It does not yet accept Alexa requests or connect to Hermes. Do not expose it publicly yet.

## Goal

Reuse an Echo speaker as the microphone, wake-word interface, and speaker for a private Hermes Agent instance:

```text
Echo -> Alexa cloud -> signed HTTPS request -> Rust bridge -> private Hermes profile
     <- spoken Alexa response             <- safe application result
```

This project is intentionally a thin bridge. Hermes remains responsible for models, memory, tools, and messaging.

## Security model

The bridge is designed around narrow, authenticated ingress:

- Bind the Rust process to loopback by default.
- Publish only the exact Alexa endpoint through a path-scoped reverse proxy or tunnel.
- Verify Amazon's certificate and request signature against the exact raw body.
- Reject stale requests, unexpected Skill IDs, and unexpected Alexa user IDs.
- Call a dedicated, constrained Hermes profile only after verification succeeds.
- Keep the Hermes dashboard, gateway, credentials, and filesystem private.
- Escalate sensitive or long-running operations to an authenticated messaging channel.

See [the threat model](docs/threat-model.md) before implementing or deploying Alexa ingress.

## Architecture

The project follows a pragmatic clean-architecture pattern:

```text
Domain <- Application <- Infrastructure
                    ^
                  app.rs
             composition root
```

Provider wire formats stay in infrastructure. Use cases depend only on application ports and domain concepts. See [Architecture](docs/architecture.md).

## Local development

Requires Rust 1.85 or newer.

```bash
cargo run
curl http://127.0.0.1:8780/health
```

Optional environment variables:

```bash
BRIDGE_HOST=127.0.0.1
BRIDGE_PORT=8780
RUST_LOG=info
```

Quality gates:

```bash
python3 scripts/check_dependencies.py
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

## Initial roadmap

1. Implement and test Amazon request-certificate and signature verification.
2. Handle a signed `LaunchRequest` with a static spoken response.
3. Add a provider-independent `HandleVoiceTurn` use case.
4. Implement a loopback-only Hermes conversation adapter.
5. Add latency handling and authenticated asynchronous fallback.
6. Deploy as a sandboxed service behind one exact public path.

No milestone is considered deployable until rejected ingress is proven to cause zero downstream Hermes calls.

## Non-goals

- Another generic LLM abstraction
- A hosted SaaS
- Direct public exposure of Hermes
- Voice-triggered privileged tools without a separate approval boundary

## Contributing

Please read [AGENTS.md](AGENTS.md) for architecture, security, and verification requirements. Security reports should follow [SECURITY.md](SECURITY.md).

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.

Amazon Alexa is a trademark of Amazon.com, Inc. Hermes Agent is developed by Nous Research. This is an independent community project and is not affiliated with or endorsed by Amazon or Nous Research.

# Threat Model

## Protected assets

- Hermes credentials, memories, tools, and control plane
- VPS filesystem and processes
- Private user speech and generated answers
- Alexa account and Skill identity
- Messaging escalation channels

## Trust boundaries

1. Echo device to Amazon Alexa cloud
2. Amazon Alexa cloud to the public HTTPS path
3. Public path to the loopback Rust bridge
4. Rust bridge to the constrained Hermes profile
5. Constrained Hermes profile to privileged tools or messaging

The public path is untrusted even when it is difficult to guess.

## Principal threats

- Forged Alexa requests
- Replay of a previously valid request
- Skill or account confusion
- Request-body mutation before signature verification
- Oversized payload or connection exhaustion
- Certificate URL abuse and server-side request forgery
- Prompt injection through spoken content
- Privilege escalation from the Alexa profile
- Sensitive speech or credentials written to logs
- Public exposure of the Hermes dashboard or generic API

## Mandatory controls before public deployment

- Bridge binds only to `127.0.0.1` or a Unix socket.
- Reverse proxy/tunnel publishes one exact Alexa path; unrelated paths return 404.
- No new raw public firewall port is opened.
- Validate Amazon certificate URL constraints before certificate retrieval.
- Validate certificate chain, subject, validity, and request signature over exact raw bytes.
- Enforce timestamp tolerance and replay protection.
- Allowlist the configured Alexa Skill ID and expected Alexa user ID.
- Enforce method, content type, body size, timeouts, and rate limits.
- Reject first; parse into a typed verified request second; call Hermes last.
- Use a dedicated unprivileged OS service account and hardened service sandbox.
- Use a dedicated Hermes profile with safe/read-only tools initially.
- Redact request bodies, speech, certificates, tokens, and Hermes output from routine logs.
- Prove in tests that every rejected request causes zero Hermes calls.

## Long-running and privileged work

Alexa's synchronous response window is not a safe approval channel. Long-running results may be delivered through an authenticated messaging platform. Privileged actions require a separate authenticated approval flow and must not be enabled in the initial Alexa profile.

## Deployment gate

A working static response is not deployment evidence. Public deployment remains blocked until signature verification, identity allowlists, negative-path integration tests, service sandboxing, and exact-path exposure are complete and reviewed.

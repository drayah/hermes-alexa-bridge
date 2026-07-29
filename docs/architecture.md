# Architecture

## Objective

Keep Amazon, Axum, Hermes transport, persistence, and deployment details replaceable without changing domain rules or application use cases.

## Dependency direction

```text
Domain <- Application <- Infrastructure
                    ^
                  app.rs
             composition root
```

- `domain` contains provider-independent concepts and invariants.
- `application` contains use cases, application errors, and outbound port traits.
- `infrastructure` contains Axum, Amazon wire DTOs, request verification, Hermes transport, clocks, and persistence adapters.
- `app.rs` is the only composition root and may know every layer.
- `main.rs` initializes process concerns and delegates to `app`.

The dependency-check script rejects domain imports of application/infrastructure and application imports of infrastructure; it is intended to become a required CI check.

## Planned Alexa request flow

```text
Raw HTTPS request
  -> body-size limit
  -> preserve exact raw bytes
  -> Amazon certificate and signature verification
  -> timestamp/replay verification
  -> Skill ID and Alexa user-ID allowlists
  -> parse provider wire request
  -> VerifiedVoiceTurn
  -> thin handler
  -> HandleVoiceTurn.execute(...)
  -> HermesConversation application port
  -> loopback Hermes adapter
  -> provider-independent VoiceTurnResult
  -> Alexa wire response/SSML mapper
```

No Hermes call may happen before the verified input exists.

## Boundary rules

- Amazon request/response JSON and SSML stay under `infrastructure/adapters/http/wire`.
- Certificate retrieval and cryptography stay under infrastructure security modules.
- Hermes HTTP/CLI/API DTOs stay in the concrete Hermes service adapter.
- Application ports describe what a use case needs, not the shape of a provider API.
- Handlers translate and delegate; business branching belongs in domain or use cases.
- `AppContext` should expose pre-wired use cases rather than raw privileged dependencies.

## Proportionality

This is a small bridge. Add modules and ports only when behavior requires them. The first functional slice should contain one verified inbound flow, one use case, one outbound Hermes port, and one concrete adapter.

# Security Policy

## Supported versions

This project is pre-alpha. Only the latest commit on `main` is considered for security fixes.

## Reporting a vulnerability

Please do not open a public issue for a suspected vulnerability. Use GitHub's private vulnerability reporting feature on this repository.

Include:

- A concise description of the impact
- Reproduction steps or a minimal proof of concept
- Affected commit or version
- Suggested mitigation, if known

Do not include real credentials, private speech, or production request payloads.

## Deployment warning

The current scaffold is not ready for public Alexa traffic. Follow `docs/threat-model.md`; never expose a generic Hermes endpoint or bypass Amazon request verification.

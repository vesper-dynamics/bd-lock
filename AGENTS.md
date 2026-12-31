# Working on bd-lock

Probe the session-lock protocol. Never a real authenticator.

Follow the [shared rules](../baby-dragon/AGENTS.md). [HANDOFF.md](HANDOFF.md) says what is true now.

**Start in** [docs/authentication.md](docs/authentication.md).

**Rules here**

- Do not query PAM or user credentials, change the host login, register a default locker or access the active seat.
- Use isolated virtual Wayland compositors only.
- Keep protocol state separate from buffer generation.

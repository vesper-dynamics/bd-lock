# Contributor guidance

The protocol probe is never a real authenticator. Use only synthetic fixtures
and isolated virtual Wayland compositors; do not query PAM or user credentials,
change the host login, register a default locker or access the active seat.
Keep protocol state separate from buffer generation. Run scripts/check.

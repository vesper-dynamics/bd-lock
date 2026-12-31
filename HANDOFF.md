# bd-lock · handoff

Updated 2026-12-31.

## True now

- A protocol probe with a timed unlock. It has no real authentication.
- The PAM fixture passes against synthetic accounts in private namespaces.
- Daily locking uses `swaylock` through bd-compositor instead.

## Broken or untested

- No GPUI lock surface, trusted helper or native seat validation.

## Next

- Decide whether to build a native lock screen after `swaylock` works in daily use.

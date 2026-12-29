# Baby Dragon Lock — protocol probe

<img align="right" src="assets/repo-mark.svg" width="96" height="96" alt="Lock repository mark">

**Development-only nested Wayland test client. Not an authenticated lock screen.**

Exercises ext-session-lock-v1 over a dedicated inherited socket only. Renders
one opaque synthetic SHM test card, waits for the compositor's confirmed lock
event, and supports a timed test unlock or deliberate disconnect. It never
reads passwords, accesses PAM, connects to a host desktop or registers a login
manager. The compositor remains responsible for enforcing lock isolation.

```sh
./scripts/check
./target/debug/bd-lock --help
```

Direct invocation is refused without the explicit test-harness marker, inherited socket, and restricted Baby Dragon registry/output. These are misuse guards, not authentication.
Use the compositor’s private `./scripts/lock-protocol-smoke` test. The harness simulates presentation; neither production compositor mode advertises the lock protocol. This is not a system lock.
Native lock, secure recovery, real authentication and a GPUI lock surface
backend remain work, and this probe must **not** be installed as a locker.

## Real Linux-PAM boundary verification (synthetic only)

```sh
./scripts/pam-fixture-check
```

This separate, uninstalled C test client uses **actual libpam** and
`pam_unix.so` to authenticate a synthetic password and check the synthetic
account. It creates a fresh user/mount/net/PID namespace and private tmpfs
`/etc`, `/run`, `/tmp` and `/var/log`; host authentication configuration
and account files are not used. Correct password succeeds, wrong password,
cancellation and unknown account are denied. The binary refuses all
nonfixture environments before a PAM call. This proves the PAM boundary
in isolation, not a usable system lock; no runtime unlock is connected to it.

[Production acceptance gates](docs/authentication.md)

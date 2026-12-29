# Development checkpoint

The client probes an explicitly designated private Wayland test socketpair. The compositor’s private protocol smoke exercises valid configure/ack, opaque SHM, timed unlock and disconnect after a simulated presentation. Neither nested nor native runtime advertises the global.
A bounded anonymous SHM buffer is generated only after configure. Unlock is
available only as a labelled timed protocol exercise; there is no real auth.
Native session integration and GPUI lock surface support remain unimplemented.

Actual synthetic PAM verification: `./scripts/pam-fixture-check` compiled
the guarded uninstalled libpam client; correct password + account verified,
incorrect password, cancelled conversation and nonexistent account denied.
Private `/etc`, `/tmp`, `/run` and `/var/log` tmpfs inside fresh user/mount/
network/PID namespaces, no host login/authentication files, sockets or real
credentials used. Production Wayland unlock remains disconnected from this
fixture; secure scanout, trusted helper IPC and actual native-seat validation
are still required.

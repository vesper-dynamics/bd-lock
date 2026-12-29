# Authentication and production lock acceptance

The existing Wayland client is a protocol test probe. No production
compositor currently advertises the private lock global. Its test timed
unlock is synthetic protocol behavior and **must never be used as an auth
result**.

`fixtures/pam_fixture.c` and `scripts/pam-fixture-check` separately verify
the real Linux-PAM boundary with actual `pam_authenticate` and
`pam_acct_mgmt` using `pam_unix.so` against a synthetic local account.
The helper is compiled into an owned temporary build directory and removed
at the end, checks its non-initial UID mapping, tmpfs mounts and fixture
marker before PAM. The script masks host account data, PAM configuration,
system sockets and log directories inside a fresh mount namespace. It never
takes a real password as an argument, never runs a session or sets a file's
privilege bits. Wrong, cancelled, unknown and correct synthetic challenge
results are asserted independently. This is actual authentication of an
isolated test account, not evidence of real desktop authentication.

Before a production lock is offered:

1. Compositor must confirm a presented opaque frame on every live output
   before acknowledging the lock, gate all non-lock input/discovery/capture
   throughout the lock, and remain opaque on crash, new output or resume.
2. Use an explicitly configured PAM service owned by the trusted system
   administrator, bound to the actual logged-in session UID rather than
   username selected by the client. Do not load a fallback permissive
   service, and do not infer auth from UI or Wayland protocol events.
3. A separate trusted authentication helper owns PAM's conversation.
   Bind each attempt to the active lock generation, expected UID and
   trusted helper process; only authenticated successful PAM plus account
   validation for that exact attempt permits unlock. Wrong credentials,
   cancellation, helper exit, IPC uncertainty and timeout stay locked.
   Secret input must be isolated to the trusted lock surface, never logged,
   clipboarded, persisted or sent in arguments/environment; bound attempt
   rate and buffer sizes and review PAM-owned memory lifetime.
4. Test in a disposable VM (not the host) with synthetic accounts, real
   PAM helper, actual foreground VT/scanout, lock crash and output hotplug,
   keyboard and suspend/resume. Verify attacker clients cannot intercept
   input or reveal content and cannot unlock another session.
5. Confirm separate secure recovery after failed locker/auth helper; do not
   implement a timed unlock or a generic admin bypass.

No production PAM policy or helper installation is included.

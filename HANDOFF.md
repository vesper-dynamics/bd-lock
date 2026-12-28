# Development checkpoint

The client probes an explicitly designated private Wayland test socketpair. The compositor’s private protocol smoke exercises valid configure/ack, opaque SHM, timed unlock and disconnect after a simulated presentation. Neither nested nor native runtime advertises the global.
A bounded anonymous SHM buffer is generated only after configure. Unlock is
available only as a labelled timed protocol exercise; there is no real auth.
Native session integration and GPUI lock surface support remain unimplemented.

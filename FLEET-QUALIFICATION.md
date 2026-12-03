# Fleet DNS qualification

The selected source is the owned fork's `v0.26.3` tag at
`bd37cafbdd86112a6da32878f8c9bab22e14377e`. Fleet tracking follows
`hickory-dns/hickory-dns` by merge, as declared in Stuff's
`fleet/upgrades.toml`. The fleet promotion mode is a Git pin.

The candidate resolver graph disables default features and enables `system-config`.
It selects Hickory resolver, net and proto from that revision. It does not select
Tokio, TLS or DNSSEC. Linux selects `resolv-conf`; Darwin also selects
`system-configuration`. Tests have a separate dependency graph. Hickory's
test support enables Tokio for its own test cases.

On x86-64 Linux musl, the September 15 nightly compiled the fork's locked
`hickory-proto` and `hickory-resolver` library tests with resolver
`system-config` enabled. All 226 protocol tests and 71 local resolver tests
passed. One resolver test was ignored and 28 were filtered. The run had no
network access and excluded tests that query public resolvers. The resolver
test fixtures came from the pinned source tree. The locked test dependencies
were obtained from crates.io because the configured Stuff index did not contain
the locked `aws-lc-rs` version. That optional package is not in the candidate
production graph.

On native macOS ARM64, the same source, lock, compiler date, feature selection
and public-network exclusions passed all 226 protocol tests and 66 resolver
tests. One resolver test was ignored and 28 were filtered. The test count
differs because the resolver has platform-specific tests.

On ARM64 Linux musl, the same test selection passed 226 protocol and 71 resolver
tests. One resolver test was ignored and 28 were filtered. The test binaries
were cross-built on x86-64 Linux and executed in a network-disabled native ARM64
VM. Their SHA-256 values were `f7ac66bef5c5ad669c5a9017a0ffeedcf63a1c4eb6f0fb0cb12ed72112b1ee27`
for proto and `583147d6294627c185c55b338a8f5c0aeea42ec38c2453969692e1c4587ad83d`
for resolver. Both checksums matched inside the VM.

Smolith's test-only runtime and packaged dependency proof is recorded at
[`214bb8d64`](https://github.com/laputa-systems/smolith/commit/214bb8d64).
The proof disables resolver default features without enabling `system-config`.
It exercised UDP, UDP-to-TCP fallback with an explicit local TCP bind, a
deadline, and cancellation with task teardown. The four peer cases passed on
x86-64 Linux musl, macOS ARM64 and ARM64 Linux musl. The Linux ARM64 test
binary was cross-built and executed natively. Production h12tiny continues to
use its system resolver.

The test-only runtime proof is not a release or production adapter. Secure
transports, DNSSEC and downstream consumer integrations require their own
qualification. Release publication and a production DNS switch are pending.

# Test trust store: TEST KEYS ONLY

The four files are the public halves (32 and 2,592 bytes, raw) of two **test** keys:

- `TEST-ONLY-origin-kernel.ed25519` and `.mldsa87`: an `origin-kernel` key, for the kernel's image;
- `TEST-ONLY-origin-boot-program.ed25519` and `.mldsa87`: an `origin-boot-program` key, for the
  first program's image (ADR-0002 Amendment 8, F2).

**Neither is a release key, and neither must ever sign anything real.** Their private halves are
derived from public text, so anyone can recompute them. They exist so that the boot tests can prove
the signature paths end to end (ADR-0002 B2 step 3 and Amendment 8, errata V4).

A loader built with the Cargo feature `test-trust-store`, or with `developer-mode`, which
includes it, compiles these keys in and says so on every boot:

```text
origin-boot: TEST trust store: this loader trusts a development key and must never ship
```

A loader built without those features has an empty trust store and refuses every kernel and every
program: the safe failure, until Origin's own root and kernel keys exist. A build that holds these keys
cannot be built with a non-zero build number (`origin-version.toml`), which release
engineering sets, so a released loader cannot hold them.

No private key is stored in this repository, and none is written to disk by the boot tests.
`cargo xtask boot-test` derives the private keys in memory, with `onbf-pack`'s library, from the
texts `TEST_KEY_TRUSTED` in `developer-tools/xtask/src/main.rs` and `TEST_KEY` in
`developer-tools/xtask/src/first_program.rs`, signs with them in memory, and
checks that their public halves match these files (ADR-0011 Amendment 4, T1; TASKS item 60, which
ended the key file it wrote under `target/xtask/test-keys/`).

To regenerate these files after changing a text, remove them and any old key file (`keygen`
never overwrites anything), and run these from the repository root:

```bash
cargo run --package onbf-pack -- keygen --insecure-test-seed "TEST-ONLY origin-kernel key 1: the test trust store holds it" --key /tmp/test-origin-kernel.key --public-ed25519 boot/uefi/trust/TEST-ONLY-origin-kernel.ed25519 --public-mldsa boot/uefi/trust/TEST-ONLY-origin-kernel.mldsa87
```

```bash
cargo run --package onbf-pack -- keygen --insecure-test-seed "TEST-ONLY origin-boot-program key 1: the test trust store holds it" --key /tmp/test-origin-boot-program.key --public-ed25519 boot/uefi/trust/TEST-ONLY-origin-boot-program.ed25519 --public-mldsa boot/uefi/trust/TEST-ONLY-origin-boot-program.mldsa87
```

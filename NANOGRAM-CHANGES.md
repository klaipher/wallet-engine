# How this wallet-engine differs from i582/wallet-engine

Upstream: https://github.com/i582/wallet-engine. Base: 88df18f ("fix(rust): resolve signData decoder clippy warnings",
Telegram-iOS 13.5's pin; merged 2026-12-01 over the earlier base e59e0d8). Ours: branch
`nanogram`, used by Nanogram for iOS and Android. History: [CHANGELOG.md](CHANGELOG.md) (its Unreleased section lists our
additions).

### Binding generator dependencies
- What: xtask uses UniFFI without a separate cbindgen dependency.
- Why: the generator has no cbindgen call sites, and Cargo checks unused manifest dependencies.
- Where: `xtask/Cargo.toml`, `xtask/Cargo.lock` (569390f).
- Upstream: yes, if the generator uses the same backend.
- Sync: check `cargo metadata --manifest-path xtask/Cargo.toml --locked` and the generated API after a change of backend.

### Fuzz target for untrusted input
- What: `fuzz/` (cargo-fuzz): `signData` cells with their TL-B schema, `BoC` bytes, `ton://transfer` links and addresses
  through the exported functions. Run `cargo +nightly fuzz run inputs`.
- Upstream: no.

### Vendored `ton`: metadata without a panic
- What: `JettonMetadata::from_data` ignores `decimals` that are no number from 0 to 255 (it panicked); `forbid(unsafe_code)`.
- Where: `vendor/ton/src/tep/jetton/jetton_metadata.rs`, `vendor/ton/src/lib.rs`, `tests/vendored_ton.rs`.
- Upstream: no.

### Dependency versions with security fixes
- What: `serde_json` =1.0.157 and `curve25519-dalek` =4.1.4 where upstream pins 1.0.151 and 4.1.3, and `serde` =1.0.230
  where it pins 1.0.229 (withdrawn from crates.io), in the manifests and
  lock files of every workspace here.
- Why: RUSTSEC-2026-0650, -0649, -0659 (serde_json) and -0620 (curve25519-dalek).
- Upstream: no; drop the difference when upstream's pins pass these versions.

### Delivery forms and previews (from the Android fork)
- What: `prepare_nft_transfer`, `preview_key_rotation`, `external_boc` and `internal_boc` on `PreparedKeyRotation`, and
  `TonConnectDerivedSession::encrypt_envelope` and `decrypt_envelope`.
- Where: `src/engine/nft_transfer.rs`, `src/engine/key_rotation.rs`, `src/engine/preview.rs`, `src/wallet/key_rotation.rs`,
  `src/ton_connect/derived.rs`, `src/domain/nft_send.rs`.
- Upstream: no. These come from klaipher/wallet-engine 5c65e47c, written for the Android app.
- With upstream's gasless delivery variant (`PrepareTransferRequest.gasless_messages`, 88df18f's range):
  `prepare_nft_transfer` passes `None`, so both delivery forms carry the same TEP-62 message, as before.
- Proof wording: the files of the three feature commits are blob-identical to 5c65e47c except `src/wallet/mod.rs`, which
  differs on purpose: it keeps `mod recipient_public_key` (5c65e47c removes that module; see the next section).

### Recipient key for encrypted comments
- What: the recipient public key is verified by default, as upstream does. The new `trust_recipient_public_key` field
  (default false) uses a supplied key as is, for recipients that rotated their signing key.
- Where: `src/domain/encrypted_comment.rs`, `src/engine/encrypted_comment.rs`, `web/src/types.ts`.
- Upstream: no.

### `forbid(unsafe_code)` in the source
- What: the crate attribute, besides the lint of `Cargo.toml` that Bazel does not pass. The C++ bindings generator is on
  edition 2024.
- Where: `src/lib.rs`, `bindgen/cpp/bindgen/Cargo.toml`.
- Upstream: yes, as is.

### UniFFI binding generation
- Wallet and Apple, Kotlin and C++ binding generators use UniFFI 0.33.0. The Swift postprocessor validates the generator's Sendable callback shape.

- The C++ generator loads component interfaces with BindgenLoader. When updating UniFFI, verify the library output matches individual crate generation and check that UDL overrides still apply. Independent types use a stable order.

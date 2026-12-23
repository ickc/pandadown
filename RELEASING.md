# Releasing pandadown

One version, the crate's, SemVer and plain (`0.1.0`), tagged `vVERSION`. While
it is 0.x, a change that breaks the API or the command takes a new minor
version: dependants that ask for `0.1` must go on building. pfm has versions of
its own (`CHANGELOG.md`).

A release is:

- the crate `pandadown` on crates.io;
- a GitHub release with `SHA256SUMS`, the command for linux-64, linux-aarch64,
  linux-64-musl, linux-aarch64-musl, osx-64, osx-arm64, win-64 and win-arm64
  (`pandadown-VERSION-PLATFORM.tar.gz`), and `pandadown.wasm` (what
  `js/pandadown.mjs` loads, as `scripts/build-wasm` builds it), with the notices
  that go with it (`scripts/notices` writes those of the Rust crates).

The Linux archives are built by CI's `linux` jobs, which the release takes as
they are: the glibc ones in `manylinux_2_28` (glibc 2.28), the musl ones
static, in `musllinux_1_2`, with mimalloc (the images by digest, in
`scripts/linux-container`). `scripts/check-linux` checks both and runs them in
older and newer systems; `scripts/ci-local linux` does the same here, with
podman or docker, for this machine's architecture.

Nothing is published to npm from here.

panir must be on crates.io first, at the version `Cargo.toml` asks for. The
crate takes it from there; a build from this repository takes the commit that
`Cargo.toml` pins, so the two are to be kept the same code.

## One-time setup (needs the accounts)

- In the repository's settings, create the environment `crates` (optionally
  with required reviewers, to approve each release).
- crates.io's trusted publishing needs the crate to exist: publish the first
  version by hand (`cargo publish`, with a token from crates.io), then in the
  crate's settings, "Trusted Publishing": owner `ickc`, repository
  `pandadown`, workflow `release.yml`, environment `crates`.

## Each release

1. Set the version in `Cargo.toml`, `cargo update -p pandadown` (for
   `Cargo.lock`), and give `CHANGELOG.md` its entry, `## pandadown VERSION
   (date)`, which is the release's text. Commit, push; wait for CI.
2. Rehearse: run the "Release" workflow by hand (`gh workflow run Release`).
   It builds, checks and packs everything and publishes nothing.
3. `git tag vVERSION && git push origin vVERSION`. The workflow checks that the
   tag is the crate's version, runs CI, publishes to crates.io, then makes the
   GitHub release. A version crates.io already has, and a GitHub release that
   already exists, are left.

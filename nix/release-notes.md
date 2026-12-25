herdr-core 0.1.23, built from upstream commit [`d214843`](https://github.com/herdrdev/herdr-core/commit/d21484342a1431b018f41e753b328ad049983649) (tag `v0.1.23`) plus one fix that is still waiting upstream in [#734](https://github.com/herdrdev/herdr-core/pull/734). It calls itself `0.1.23-1`. This is a personal build, not a herdr-core release: once an upstream release has the fix, use that instead.

**Fixed**

- An agent that exits without clearing its status no longer stays listed when its shell was started with an option that takes a value, such as `fish -i -C "…"` or `bash --rcfile file -i`. Entries left behind before the update clear by themselves within a second or so of the new core starting ([#734](https://github.com/herdrdev/herdr-core/pull/734)).
- An agent started from an interactive shell's rc file, or by such an option, keeps its status until it exits ([#420](https://github.com/herdrdev/herdr-core/pull/420), by Danipulok).

**Changed**

- `hc --version`, `hello` and `server.status` say `0.1.23-1`, so an installer can tell this build from the release and restart a running core. Adding a machine still downloads the 0.1.23 release for it, which does not have the fix.

**Install**

- The archive holds `herdr-core`, `LICENSE`, `THIRD-PARTY-NOTICES` and the agent skill `SKILL.md`. Link `hc` to `herdr-core`. The binary is dynamically linked against glibc and libgcc, for x86_64 Linux.
- On NixOS, use `autoPatchelfHook` with `stdenv.cc.cc.lib`. The recipe is the flake on the [`nix`](https://github.com/yebei199/herdr-core/tree/nix) branch: nixpkgs' own recipe with this branch's sources.
- `hc server restart` replaces a running 0.1.23 and keeps its terminals. Going back to 0.1.23 works the same way.
- Check where it was built: `gh attestation verify herdr-core-0.1.23-1-x86_64-linux-gnu.tar.gz --repo yebei199/herdr-core`.

**Known limits and not verified**

- With fish 3.7, an agent started by `-C` itself without job control can stay listed after it exits, in the first shell a new account starts: fish generates completions in the background then, and that child stays in the shell's process group. fish 4.9 does not do this. The status is kept too long, never cleared too early.
- A build of the same sources on NixOS with fish 4.9.3 was switched to from 0.1.23 and back in an isolated session with 47 terminals; other setups were not tried.
- Adding a machine needs `curl`, `sha256sum` and `tar` with gzip on `PATH`; nixpkgs' build brings its own. Adding one that already runs hc was tried, installing hc there was not.
- Only for Linux x86_64. macOS, Windows and other CPUs are not built.

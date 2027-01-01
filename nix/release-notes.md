herdr-core 0.1.23, built from upstream commit [`d214843`](https://github.com/herdrdev/herdr-core/commit/d21484342a1431b018f41e753b328ad049983649) (tag `v0.1.23`) plus a few changes that no upstream release has yet. It calls itself `0.1.23-6`. This is a personal build, not a herdr-core release: once an upstream release has these changes, use that instead.

**Fixed since 0.1.23-5**

- What you type at a shell prompt no longer lands one row below it. After output without a line break at its end, such as the `^C` of a stopped command, fish prints `⏎` and wraps onto a row that it then erases. Every repaint (another tab, a split, a reconnect) left that empty row out, so the prompt moved up and the cursor did not. In hc-tui, stopping a command and then splitting the pane showed it every time before, and no longer does.
- An unfinished image upload can no longer grow past the limit for stored images. The work is upstream's ([`d8bfa75`](https://github.com/herdrdev/herdr-core/commit/d8bfa75)).

**Fixed since 0.1.23-4**

- The right part of a full-screen program such as Claude Code no longer stays blank after its window was narrow for a moment. A program that is busy until the old size is back sees no change and never repaints what the shrink cut off. Its grid now shrinks with its next output, or after 5 silent seconds. With Claude Code frozen while the window went narrow and back, 13 of 13 tries lost the right part before, none of 13 now.
- Removing a terminal while an older list of terminals is being written no longer leaves out the last screen that list needs.

**Fixed since 0.1.23-3**

- Typing no longer stalls in every terminal while a busy disk takes its time to save a client's layout (`doc.set`: opening, closing, moving or renaming a pane in hc-tui) or the last screen of a terminal that ended. Both used to be written on the thread that forwards your keys. With every sync made to take 2 seconds, the slowest echo went from 2003 ms to under 2 ms.

**Fixed since 0.1.23-2**

- An agent that exited could still stay listed when its shell had a finished background job it had not cleaned up yet. fish leaves such jobs while it waits at its prompt, for example the one atuin starts after each command. Entries left behind this way clear by themselves within a second or so of the new core starting ([#734](https://github.com/herdrdev/herdr-core/pull/734)).

**Changed since 0.1.23-1**

- A program that asks to be told its size in-band (mode 2048) gets every new size, in order with its output, also while another window is attached. Before, it could keep an old one. This needs a client that supports it, on a path where every hc is this new. The work is upstream's, by Ogulcan Celik ([`469c7c3`](https://github.com/herdrdev/herdr-core/commit/469c7c30663f08b63f82c1929af21112eeddea74), [`659a754`](https://github.com/herdrdev/herdr-core/commit/659a754703124dea701df9d4a2b9b3852006723f), [`fae26f2`](https://github.com/herdrdev/herdr-core/commit/fae26f209609bd3207b9eae587444d8d175f91eb)).
- A terminal now keeps its size when the window that set it closes, or when all windows close. Another window that is still open takes over when you focus, resize or type in it. Before, the size changed at once. The `headless` setting now only gives the starting size of a new terminal.
- Typing should no longer stall while the disk is busy and hc runs commands without a terminal (`hc exec`): they no longer write to the disk on the thread that forwards your keys.

**Also in this build, as in 0.1.23-1**

- An agent that exits without clearing its status no longer stays listed when its shell was started with an option that takes a value, such as `fish -i -C "…"` or `bash --rcfile file -i` ([#734](https://github.com/herdrdev/herdr-core/pull/734)).
- An agent started from an interactive shell's rc file, or by such an option, keeps its status until it exits ([#420](https://github.com/herdrdev/herdr-core/pull/420), by Danipulok).
- `hc --version`, `hello` and `server.status` say `0.1.23-6`, so an installer can tell this build from the release and restart a running core. Adding a machine still downloads the 0.1.23 release for it, which has none of these changes.

**Install**

- The archive holds `herdr-core`, `LICENSE`, `THIRD-PARTY-NOTICES` and the agent skill `SKILL.md`. Link `hc` to `herdr-core`. The binary is dynamically linked against glibc and libgcc, for x86_64 Linux.
- On NixOS, use `autoPatchelfHook` with `stdenv.cc.cc.lib`. The recipe is the flake on the [`nix`](https://github.com/yebei199/herdr-core/tree/nix) branch: nixpkgs' own recipe with this branch's sources.
- `hc server restart` replaces a running 0.1.23 or any earlier build of it and keeps its terminals. Going back works the same way.
- Check where it was built: `gh attestation verify herdr-core-0.1.23-6-x86_64-linux-gnu.tar.gz --repo yebei199/herdr-core`.

**Known limits and not verified**

- The prompt fix was tried with fish in hc-tui on one machine, with a debug build. zsh, which does much the same with its `%`, was not tried.
- A window that attaches with history has one empty row between the history and the screen. Narrowing the terminal can bring that row into view.
- A program that stays frozen for more than 5 seconds while its window is narrow can still lose the right part once the window is wide again.
- With fish 3.7, an agent started by `-C` itself without job control can stay listed after it exits, in the first shell a new account starts: fish generates completions in the background then, and that child stays in the shell's process group. fish 4.9 does not do this. The status is kept too long, never cleared too early.
- The stall was measured with a debug build of this source and an artificially slow sync, not on a disk that was really busy. Reading the screen of a finished terminal still reads the disk on that thread, and so do the lists of machines and of cores that dialed in when they change.
- Window sizes were tried with real clients on one machine, with focus reports sent by the test, not by a real terminal window. Two computers were not tried.
- Machines on different builds were tried with two sessions on one computer: sizes then work as in the older build.
- Adding a machine needs `curl`, `sha256sum` and `tar` with gzip on `PATH`; nixpkgs' build brings its own. Adding one that already runs hc was tried, installing hc there was not.
- Only for Linux x86_64. macOS, Windows and other CPUs are not built.

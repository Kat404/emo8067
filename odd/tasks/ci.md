> **Historical Rust plan — superseded.** This document records the design of the
> Rust-era CI (`cargo fmt`, clippy, nextest). After the T16 cutover the live
> CI is `.github/workflows/blood.yml` (Blood 0.0.26, Clang 18+,
> `blood check --frozen`, `blood lint`, `blood test --all-reaching --release`),
> `.github/workflows/hardware-gate.yml`, and the plan in
> `odd/tasks/blood-rewrite.md` (T15–T24). Kept verbatim for history; do not
> treat its Cargo commands as current.

# The CI — the tree's own witness

Objective: the project's gates run on every push, and not only the ones the
maintainer remembers to run. The same three commands every unit is closed
with — `cargo fmt --all --check`, `cargo clippy --workspace --all-targets
--all-features -- -D warnings` and `cargo nextest run --workspace` — plus
the release build, the declared floor, the two other platforms the README
promises, the transcription gates, and the deep gate over every capture.
Branch: `feat/ci` (from `feat/gui`'s tip — L4 says why). Delivery: one work
unit, one commit. Test runner: `cargo nextest run --workspace`.

**Risk: item 5** — the unit touches delivery and nothing else: a workflow
that runs the project's own commands on GitHub's runners, and a deep gate
that downloads 160 MB from a third party. No line of the tree's behaviour
changes, and the tree's own tests are the evidence: the workflow's commands
are the commands the maintainer already runs by hand.

Written 2026-11-26, after the maintainer's request (L1).

## Why this and not more

Every unit of this project so far has been closed with the three gates run
by hand, and every one of them found something: the `LAHF`/`SAHF`
transposition, the 80186's register order, the `A8`/`A9` case. The gates
work. What has never existed is the tree checking itself, so a red suite is
found at the end of a unit instead of at the push that caused it.

The maintainer's notice is the reason the matrix is as wide as it is: the
minutes are free for a public repository, so there is no reason to run one
platform, one toolchain, or one gate.

What the workflow adds over the hand run, and nothing else:

- the **floor** (1.95) is checked on its own, and nothing on the
  maintainer's machine checks it — the machine's toolchain is 1.100;
- **macOS and Windows** are built and tested, and the README promises both;
- the **646 000-capture gate** runs against a pinned copy of the captures;
- the **transcription gates** run on every push, not only when somebody
  remembers that the tables were edited.

## Specs

- **S1** — The everyday gate is the maintainer's own three commands,
  unchanged: `cargo fmt --all --check`, `cargo clippy --workspace
  --all-targets --all-features -- -D warnings`, and `cargo nextest run
  --workspace`. The doctests run in a `cargo test --workspace --doc` step
  because nextest does not run them. The release build
  (`cargo build --workspace --release`) is in it as well, because the
  release profile is not the debug one: thin LTO and `panic = "abort"` are
  in it.
- **S2** — The declared floor is a job of its own: the workspace builds and
  the suite passes on the **floor the workspace declares**. A job reads
  `rust-version` out of `Cargo.toml`'s `[workspace.package]` after
  checkout, passes that value to the toolchain installation, and the floor
  job's displayed name shows the same version — so it follows the claim
  when the claim moves (the GUI
  raised it from 1.85 to 1.95) and nobody has to remember to edit the
  workflow. Clippy is not run there: the floor is a promise about what
  compiles, and a lint set belongs to the toolchain that runs it.
- **S3** — The build's system packages are named, and they are the GUI's:
  `pkg-config`, `libwayland-dev`, `libwayland-bin` and `libxkbcommon-dev`.
  eframe's Wayland backend links the Wayland client and cursor libraries,
  and the Wayland bindings generate their code with the `wayland-scanner`
  **program**. The X11 path needs no package (it loads `libX11` at run
  time) and neither does OpenGL (EGL and GLX are loaded at run time too).
  See `odd/tasks/gui.md` L1, which recorded this before anything detected
  it. They are installed on every Linux run, so the GUI is checked the
  moment it lands, and they cost nothing before it.
- **S4** — The matrix covers the three platforms the README promises. Linux
  is the gate's own runner; Windows and macOS build the release binaries
  and run the suite, and they do not fail fast against each other.
- **S5** — The transcription gates run in CI too:
  `odd/research/verify_opcodes.py` (the shape of the opcode grid and the
  flag table) and `odd/research/test_extraction_contract.py` (the two
  rules the capture extraction depends on). Both are standard library only
  and both exit non-zero when they find something.
- **S6** — The deep gate is its own workflow: all **646 000** captures,
  against the commit the committed oracle names as its source
  (`e71c68d…`), on every pull request, on a weekly schedule, on every push
  to `main`, and on demand. The extraction is pinned through
  `CAPTURES_BASE`, because the captures live on a `main` that moves and a
  gate that follows it is not a gate.
- **S7** — The advisories job is **informational**: it reports, and it does
  not stop the pipeline. The lock file's 442 crates are scanned by hand in
  every unit; this is the same scan, every push.
- **S8** — The workflow needs no secret, no self-hosted runner and no
  credential: `permissions: contents: read`, and the only things it
  fetches are the toolchain, the tools, and the captures.
- **S9** — The program runs, not only its tests: the release profile's CLI
  usage and the TUI's screenshot example, which draws a screen with no
  terminal behind it. The release test profile runs once in the Linux gate;
  the portability matrix builds the release binary, runs its CLI, and keeps
  its suite on the debug profile because release LTO links are very slow on
  the Windows runner.

## Tasks

- **T1** `S1`-`S5`, `S7`-`S9` — the everyday gate, in
  `.github/workflows/ci.yml`: the gate, the floor, the matrix, the
  transcription gates, the advisories. Route: inline. Status: **done**.
- **T2** `S6` — the deep gate, in `.github/workflows/hardware-gate.yml`, and
  the pinned capture base in
  `odd/research/extract_capture_oracle.py`. Route: inline. Status:
  **done**.
- **T3** — the plan's mirror, the handoff, and the commit. Route: inline.
  Status: **done**.
- **T4** — **the thirteen advisories the native review left open**, the
  ones L9 lists as A1 to A13. The unit is the CI's own tooling, so it
  lives in the CI's slice: the two workflows, the CLI's `--device-socket`
  arm (A2's dead increment on a non-unix target), the socket test's
  scratch directory and its missing device (A3 and A4), and the capture
  pin (A10; the fetch already retries three times, and the script now
  refuses a base that does not end with `SOURCE_COMMIT`).
  - **A1** — the floor job **reads** `rust-version` out of `Cargo.toml`
    after checkout, passes it to the toolchain installation and displays it
    in the floor job's name, so it follows the declaration when the
    declaration moves. This is **S2**, done in the PR #5 review batch
    (`odd/tasks/pr-reviews.md` S16/T17).
  - **A2** — the `#[cfg(not(unix))]` arm of `--device-socket` returns, so
    the argument increment after it is dead on Windows and macOS, and
    the warning lands in a job that never lints.
  - **A3 and A4** — the socket test's scratch directory is keyed only by
    the process id and is never removed, and the unix half never
    connects a device to the bus.
  - **A5** — the system-package block is copied into both Linux jobs.
  - **A6** — every action and the `@stable` toolchain float.
  - **A7** — no job of `ci.yml` has a `timeout-minutes`.
  - **A8** — the release binaries are built and never run.
  - **A9** — the deep gate never runs on a pull request.
  - **A10 and A11** — the capture pin lives in `CAPTURES_BASE` in the
    workflow and in `SOURCE_COMMIT` in the script; the script now asserts
    that its base ends with `SOURCE_COMMIT` (S17/T18), so the two cannot
    disagree. The deep gate's 160 MB fetch already retries three times
    (`extract_capture_oracle.py`), so the earlier "has no retry" note was
    stale and no change was needed.
  - **A12** — `pull_request` runs a fork's code on the runner, with
    `contents: read` and no secret. Nothing to change: the permission set
    is already the safe one, and the boundary is what the handoff says.
  - **A13** — the crate count in the workflow's own comment rots, and the
    same figure lives in two files.
  Route: delegated to `gentle-ai-worker`. Trigger evidence: the
  **parallelism** reason does not apply -- the unit is one unit of
  behaviour in one slice -- but the **context backstop** does: this
  session's parent context is long, and T4 is the next bounded unit to
  keep thin. The parent owns the commits.
  **Status: superseded by `odd/tasks/pr-reviews.md`.** The CodeRabbit
  review of the open pull requests covered the same ground with more
  detail and with the maintainer's decisions: its S16 is A1 (done: the
  floor now reads the declaration), its S17 is A10 and A11 (done; A11's
  retry already existed), and its S18 is A2 to A9 (done: the workflows
  are hardened, the release profile runs and a composite action holds the
  package block). A13 is resolved by dropping the stale crate count from
  the workflow comment. That plan is the record of record for the work,
  and this task is closed as covered by it.

## Log

- **L1 (2026-11-26)** — the maintainer's request, verbatim: "Prosigamos con
  el desarollo del proyecto además de recuperar las directivas de
  desarrollo. Acabo de darme cuenta que los minutos de CI/CD en remoto son
  gratuitos para proyectos públicos así que además de hacerme question
  tool para seguir construyendo emo8067 también analiza, razona y crea un
  workflow completo para GitHub Actions cubriendo lo necesario para saber
  si nuestro programa compila y está bien, o lo que creas necesario."
- **L2 (2026-11-26)** — the decisions this unit rests on, and the facts
  they came from.
  - **The tree's own gates are the workflow.** The three commands are the
    maintainer's standing ones (the directive "test runner:
    `cargo nextest run --workspace`, never `cargo test`"), so the workflow
    cannot disagree with the hand run about what the gate is.
  - **`cargo test` is not used anywhere.** The workspace has **no Rust
    doctest**: every fenced block in a doc comment is `text` or `asm`
    (35 + 30 + 5 across the crates, all of them in the crates' own
    comments and none of them Rust). nextest does not run doctests, so
    nothing is lost by not running `cargo test` — and when a Rust doctest
    does appear, the workflow needs a doctest step, which is the one thing
    this unit leaves out on purpose.
  - **The floor is read, not named.** `Cargo.toml` says
    `rust-version = "1.95"` on this branch, and the floor moves: the GUI
    raised it from 1.85, and the next raise would be another edit. The job
    takes the version out of the declaration, so the check follows the
    claim. The machine's own toolchains are 1.97.1, 1.99.1 and 1.100 —
    **1.95 is not among them**, so the floor job is one of the two parts
    of this unit that no local run can prove (the other is the Windows and
    macOS matrix).
  - **The deep gate is fast in Rust and slow in Python.** The 646 000 cases
    run in **76 seconds** (the local `cargo nextest run --workspace`
    measured it), so the cost of the deep gate is the extraction: 160 MB of
    gzipped captures in, 214 MB of text out. The workflow's timeout is 90
    minutes for that reason, and the gate's own Rust run is not the
    bottleneck.
  - **The everyday suite does NOT cover the deep gate in CI.** The gate
    stands aside when `odd/research/capture_oracle_full.txt` is absent,
    and the file is generated and gitignored. The local run covers it
    because the file is on this machine (224 MB, generated 2026-10-23);
    the CI's run does not, which is exactly why the deep gate is its own
    workflow.
  - **The captures are pinned.** The committed oracle's header names
    `source-commit: e71c68d215a6bb8c356bd4cb3842de3bef345ca9`, the local
    full oracle names the same commit, and that commit's capture files are
    reachable (HTTP 200). The workflow therefore sets `CAPTURES_BASE` to
    that commit, so the CI generates the oracle the oracle was made of.
    The script's default stays `main`, because the maintainer's own local
    runs may want fresh captures.
  - **The advisories job is informational on purpose.** The one advisory
    the lock file touches is `RUSTSEC-2022-0048` (`xml-rs` 0.8.29, an
    "unmaintained" notice withdrawn on 2023-05-04), and `xml-rs` is a
    build-dependency of `gl_generator`, so it is in no binary. A build-only
    notice is information; it is not a reason to stop the pipeline.
  - **The Windows and macOS jobs are the untested part, and so is the
    floor job.** This project has only ever been built on Linux, and
    nothing in the tree is platform-specific outside `#[cfg(unix)]`
    (`crates/core/src/transport.rs` is the only file that touches
    `std::os::unix`, and it is guarded). The first run on either platform
    is a finding about the project, not a guess about the workflow. The
    floor job is the other one: the machine has no 1.95 installed.
  - **The repository is public** (`api.github.com/repos/Kat404/emo8067`:
    `visibility: public`), which is the maintainer's reason for the whole
    unit.
- **L3 (2026-11-26)** — the local evidence, before the workflow was
  written: `cargo fmt --all --check` exits 0, `cargo clippy --workspace
  --all-targets --all-features -- -D warnings` is clean, and
  `cargo nextest run --workspace` is **903 passed, 0 failed, 0 skipped**
  (the deep gate among them, at 76.8 seconds). The workflow's commands are
  therefore known green on this tree, and a red run on a push means
  something changed.
- **L4 (2026-11-26)** — **why the branch is cut from `feat/gui`'s tip and
  not from `main`.**
  - **The tree has to stay green.** The eighty-five examples' goldens are
    local gold, and they were recorded against the BIOS's tree: the golden
    says the program stopped at `F400:01C0` — the BIOS's own `INT 16h`
    handler — after the step budget, with the BIOS data area filled in.
    On `main`'s tree the same examples stop at `STOP took INT 0x16` after
    seventeen instructions, because the BIOS is not there yet: **85 of 85
    changed**. So `main` shows that one gate red **today**, before the CI
    exists, and a branch cut from `main` would inherit it. It is not the
    CI's doing and it is not this unit's to fix: the goldens belong to the
    newer tree, and re-recording them on `main` would throw them away.
  - **The first run proves the whole workspace, the GUI included.** The
    GUI's build has never been built on Ubuntu — the wayland package list
    in S3 has never been exercised anywhere but in the plan's log — and a
    CI cut from `main` would not build the GUI at all.
  - **The cost, and the way around it.** The CI reaches `main` after the
    stack (the keyboard, the graphics modes, the GUI, the CI), so the open
    pull requests are unchecked until then. One commit is all it takes to
    go the other way: cherry-pick it onto `main` and the checks are there
    at once — the only conflict is `odd/HANDOFF.md`, which every unit
    edits.
- **L5 (2026-11-26)** — **the first run, and what it found.** The run on
  the branch's push (`45920068767`): the Gate (linux, stable) **success**,
  the Floor (rust 1.95) **success**, the Portability (macos-latest)
  **success**, The transcribed tables **success**, the Advisories
  **success** — and the Portability (windows-latest) **failure**.
  - **The Windows failure was not a workflow's bug: it was the project's.**
    `crates/cli/src/main.rs` called
    `emo8067_core::transport::socket::DeviceServer::bind`, and that whole
    module is behind `#[cfg(unix)]` (`crates/core/src/transport.rs:133`),
    so the tree did not compile on Windows at all: `error[E0433]: cannot
    find `socket` in `transport``. The core's own doc says why the socket
    is unix: "Unix only, because that is where a device on the same
    machine can reach it; a device on another machine wants a TCP socket,
    which is the same frames over a different pipe." The README promises
    Linux, macOS and Windows, and only Linux had ever been built.
  - **The maintainer chose**: fix it at once, as a short unit — the option
    behind `#[cfg(unix)]` and the CLI refusing it with a clear message
    elsewhere. That is `cfa28f0`, with a test of both halves of the
    contract (where the socket is, the bus is served on it; where it is
    not, the option is refused, says why, and makes no socket) and a test
    of the usage's half (the option is in the usage where it works and out
    of it where it does not).
  - **Two promises are proved now that never were**: the declared floor
    (**1.95**) builds the tree and passes the suite, and the tree builds
    and passes the suite on **macOS**. The Windows half is the Windows
    job's to say, once the fix is in.
  - **The matrix earned its keep in six minutes**: it found a defect that
    a Linux-only CI would have carried for the life of the project.
- **L6 (2026-11-26)** — the branch was rebased onto `feat/gui`'s tip, so
  the CI carries the GUI and every run proves the whole workspace: the
  GUI's build on Ubuntu (the wayland package list of S3 has never been
  exercised anywhere but in a log), and the GUI on macOS and on Windows
  too.
- **L7 (2026-12-01)** — **the second run, and the second defect behind the
  first.** The run on the branch's push (`45930338455`): the Gate (linux,
  stable) **success**, the Floor (rust 1.95) **success**, the Portability
  (macos-latest) **success**, The transcribed tables **success**, the
  Advisories **success** — and the Portability (windows-latest) **failure**
  again, and **for a different reason**.
  - **The socket fix worked.** The tree compiles on Windows now and 910
    tests run there. What fails is the CLI's own runner: three of
    `crates/cli/tests/runner.rs`'s tests die with the exit code
    **-1073741571** (`0xC00000FD`, STATUS_STACK_OVERFLOW) and
    "thread 'main' has overflowed its stack".
  - **The cause is the machine's own memory.**
    `crates/core/src/memory.rs`'s constructor built the address space with
    `Box::new([0; ADDR_SPACE])`, and `Box::new` builds its argument **on
    the stack** first. The address space is one mebibyte, and a Windows
    main thread has exactly one mebibyte of stack — so the constructor
    overflowed it. Linux gives a main thread eight, which is why nothing
    on the machine the code was written on could see it.
  - **The reproduction is one the project can build on its own**: `ulimit
    -s` gives a process the stack Windows gives it. On the tree before the
    fix, `bash -c 'ulimit -s 1024; ./target/debug/emo8067 run p.asm'`
    aborts with "has overflowed its stack". The bound is measured: **1024
    KiB aborts, 1280 KiB runs**, and the **release** build runs at 1024
    KiB, because the optimiser elides the temporary — which is why the
    CI's own release build never saw it and its debug build did.
  - **The fix**: the address space is a `Box<[u8]>` now, allocated and
    zeroed on the heap (`vec![0u8; ADDR_SPACE].into_boxed_slice()`), so
    nothing but the pointer is ever on the stack. The field is private,
    the machine's behaviour is unchanged, and the fix is in the core —
    where the defect is — not in the CLI, where the symptom showed.
  - **The proof, in the project's own terms.**
    - The **RED**: the new probe
      `crates/core/tests/the_machine_starts_on_a_windows_sized_stack.rs`
      runs the machine on a thread with exactly the stack Windows gives a
      main thread, and it **aborts the process** on the tree before the
      fix, with the same message Windows gave.
    - The **GREEN**: it passes on the tree after it.
    - The **differential**: the base commit's CLI and the fixed one give
      the same stdout, the same stderr and the same exit codes for
      `run`, `run --trace`, `run --golden` (two programs), the missing
      file's refusal (exit 2) and `--help`.
    - The whole tree: **954 passed, 0 failed**, clippy clean with
      `-D warnings`, `cargo fmt --all --check` exit 0, and the gate over
      all 646 000 captures green.
  - **The Windows half is still the Windows job's to say**, once the fix
    is on the branch.
- **L8 (2026-12-01)** — **the unit is verified, and the Windows job has
  said its half.**
  - **The independent verifier ran and found no blocker.** The unit's
    Risk line named item 3 — the core's memory model, which every front
    end shares — so the unit owed a verifier of its own, and it ran over
    the range `4286efb..4b67775` with this whole document.
  - **The cause was established independently, not taken on trust.** The
    baseline's `Memory::new` in the debug binary does `sub $0x100000,%r11`
    and a `sub $0x1000,%rsp` probe loop — **1 048 576 bytes of stack** —
    and then memsets the stack temporary before copying it into the heap
    box. The change's `Memory::new` does `sub $0x78,%rsp` (**120 bytes**)
    and memsets the heap allocation. A scan of every frame of **4 KiB or
    more** in the core, the TUI and the GUI found the tree's **only**
    megabyte-class frame at the baseline, and **none** after it.
  - **The boundary, measured.** The baseline's debug build needs more
    than 1024 KiB and works at 1056 KiB; the baseline's **release** build
    works at **40 KiB**, because the optimiser elides the temporary; the
    change works at **48 KiB** in both profiles. This log's own L7 claim
    ("1024 KiB aborts, 1280 KiB runs, and the release build runs at 1024
    KiB") is **true**.
  - **The RED at the whole-suite scale**: `bash -c 'ulimit -s 1024; cargo
    nextest run --workspace'` on the baseline fails **21 of the 951 tests
    of that tree** — the CLI's runner nineteen times, the device socket
    and the examples — every one of them with "has overflowed its
    stack"; on the change tree the same command runs **all 954 tests
    green**, the tree carrying three more probes than the one that was
    measured. L7 said "three tests", and that number was an artefact of
    nextest's fail-fast, which cancelled the run after three: the blast
    radius is twenty-one.
  - **The invariants hold**: the gate over all **646 000** captures
    passes on **both** trees, so the machine's final memory matches the
    chip at the baseline and at the change; and the CLI's differential is
    byte-identical in debug and release across nine command forms.
  - **The probes are in the tree** — four files, and they are the
    verifier's own:
    - `crates/core/tests/the_machine_starts_on_a_stack_smaller_than_windows_gives.rs`:
      the machine on a thread with a **sixteenth** of Windows' stack
      (64 KiB). The machine needs a few kilobytes of it, so the budget
      is generous and any mebibyte on the stack aborts the process.
    - `crates/debug/tests/the_debugger_starts_on_a_windows_sized_stack.rs`:
      the debugger's own startup — assemble, load, step — on a
      Windows-sized stack.
    - `crates/asm/tests/the_assembler_runs_on_a_windows_sized_stack.rs`:
      the assembler, which is on the runner's hot path, on a
      Windows-sized stack.
    - `crates/cli/src/main.rs`'s own test: the runner's own path —
      assemble, load, run, golden dump — on a Windows-sized stack.
  - **The verdict per spec**: S1, S3, S4, S5, S6, S7, S8 and S9 are
    **met**. **S2 is unmet in one clause** and stays open: the floor job
    **names** the version (`dtolnay/rust-toolchain@1.95`) where the spec
    says it must **read** `rust-version` out of `Cargo.toml`, so the next
    raise of the floor would need a hand edit. It is pre-existing (it
    came in with `f277bc4`), the fix is the workflow's own, and it is the
    next thing the maintainer may want.
  - **The advisories that stay open**, all pre-existing and none of them
    blockers: the actions are pinned by a mutable tag and `@stable`
    floats; the portability job builds the **release** binaries but runs
    the **debug** suite, so a release-only defect on Windows or macOS is
    invisible; the deep gate never runs on a pull request; no job of
    `ci.yml` has a `timeout-minutes`; the TUI's screenshot step writes
    its SVG and never checks it.
  - **Two numbers this plan and the workflow carried were wrong, and are
    measured now**: the lock holds **442** packages, not the 411 of S7,
    and the committed oracle holds **2 689 cases from 323 opcodes**, not
    from 245.
  - **The CI's verdict, and the half that was owed**: the run
    `46717951422` on the branch's push is green on **all six jobs** — the
    Gate (linux, stable), the Floor (rust 1.95), the Portability
    (macos-latest), **the Portability (windows-latest)**, The
    transcribed tables and the Advisories. The Windows job's verdict was
    the half L5 and L7 said was owed, and it is now given.
- **L9 (2026-12-01)** — **the native review ran over this slice, and its
  authority is burned.** Four lenses — risk, resilience, readability and
  reliability — over the whole slice that PR #3 carries, with the
  maintainer's consent, and the review was **approved**.
  - **One BLOCKER did not hold, and the provider's own refuter refuted
    it.** The resilience lens claimed that `crates/cli/src/main.rs:67`
    leaves the CLI's source unparsable: a multi-line ordinary string
    literal read as an unterminated one. Rust's ordinary string literals
    **may** contain literal newlines, the baseline already carried the
    identical text inside one such literal, and the tree's own gates say
    the opposite — 954 tests, clippy clean with `-D warnings`, and the
    CI's Linux, macOS and Windows jobs **green on this very tree**. The
    refuter refuted it, and no correction was opened.
  - **The advisories taken, because they are this project's own errors**:
    the handoff named a core probe that does not exist (the probe was
    renamed to the verifier's stricter one); the handoff's summary said
    the floor job "is read out of `Cargo.toml`" while the workflow
    **names** the version; the handoff and this plan carried stale
    counts where the tree has **954**; and the workflow's advisories
    comment still said **411** crates where the lock holds **442**.
  - **The advisories that stay open**, all informational and all
    pre-existing, one per line so that a later entry has a handle on each:
    - **A1** — the floor job **names** the version where S2 wants it read
      out of the declaration (**S2 is still unmet**).
    - **A2** — the `#[cfg(not(unix))]` arm of `--device-socket` returns, so
      the argument increment after it is dead on Windows and macOS, and
      the warning lands in a job that never lints.
    - **A3** — the socket test's scratch directory is keyed only by the
      process id and is never removed.
    - **A4** — the unix half of that test never connects a device to the
      bus.
    - **A5** — the system-package block is copied into both Linux jobs.
    - **A6** — every action and the `@stable` toolchain float.
    - **A7** — no job of `ci.yml` has a `timeout-minutes`.
    - **A8** — the release binaries are built and never run.
    - **A9** — the deep gate never runs on a pull request.
    - **A10** — the capture pin is written in two files; they are now
      checked against each other by `resolve_base` (S17/T18).
    - **A11** — the deep gate's 160 MB fetch: the script already retries
      three times, so there was no missing retry to add.
    - **A12** — `pull_request` runs a fork's code on the runner (with
      `contents: read` and no secret).
    - **A13** — the crate count in the workflow's own comment rots, and
      the same figure lives in two files.

- **L10 (2026-12-01)** — **the history was rewritten, and no commit
  carries a trailer any more.**
  - **The maintainer's audit.** The commits carried a `Co-Authored-By`
    that named the model that wrote them, and a `Signed-off-by` that
    duplicated the author's identity. The older rule of 2026-10-15 said a
    commit never carries a `Co-Authored-By` — not even one that says
    "none" — and it was acted upon then, when seven commits were
    rewritten. The maintainer restored it on 2026-12-01, and the
    `Signed-off-by` joined it: nobody asked for it, and it asserts a
    sign-off the maintainer never gave.
  - **The scope.** Fifty-four commits carried a trailer — forty-nine with
    both, five with only the `Signed-off-by` — and **fifty-six were
    recreated**: those fifty-four plus the descendants that had to be
    re-created because their parents moved. The other **190 keep their
    hash and their signature**, and **the trees did not move**: every
    branch's content is byte for byte what it was, so a clone of this
    history shares its whole past with a clone of the old one up to
    2026-11-24, where the trailers started.
  - **The three commit messages that named a hash the rewrite kills now
    name the thing in words**, because a message cannot carry the hash of
    a commit that does not exist yet. The plans and the handoff carry
    the canonical pointers, and the forty-five of them were fixed.
  - **The CI's verdict on the rewritten history**: the run `46743943225`
    on the branch's push is green on **all six jobs**, Windows included.

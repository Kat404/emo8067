> **Historical Rust-era plan — superseded and kept for the record.** The
> implementation is now the Blood package on `main` (PR #9 merged at
> `e6fc1ef`, 2026-12-30). See `README.md` and `odd/tasks/blood-rewrite.md`.

# The assembler (T13)

Objective: an assembler that takes the reference's MASM-style source and
produces the bytes. Branch: `main`. Delivery: one commit per task, each
leaving the tree green. Test runner: `cargo test --workspace`, plus the
examples in `re/extracted/app/examples/` (eighty-five of them, local gold, never
committed).

Written 2026-10-19, after the device bus closed. This is the one large piece
of construction the project has left, and it is the piece the rest of the
toolchain waits on: T12's exit criterion is the examples running, and running
them means assembling them.

## Why this and not more

Twenty-one of the tests in this repository are hand-encoded, and every
hand-encoding is an opportunity to encode the wrong thing. The project has
already paid for that twice: a `disp16` written the wrong way round, and a
program one byte short so a `jmp` landed past its end. An assembler is the
answer to both, and it is also what makes the rest of the plan safe to
change.

The reference's own grammar was recovered verbatim into
`re/FINDINGS.md`: the operand-type signatures, the thirteen `STRICT_SYNTAX`
checks, the accepted prefixes, the numeric literal rules and the register
names. That is the specification, and it is the same document the emulator is
checked against.

## Specs

- **S1** — The assembler is driven by the **same document the emulator is
  checked against**: `odd/research/documentation-guide.md` §1.3, read at
  compile time, the way `flag_contract.rs` reads §1.4. The opcode map is not
  written out a second time in the assembler, so the two cannot drift.
- **S2** — MASM-style source: the instruction mnemonics of §1.3, the
  operand forms of §1.3 (`r/m8`, `r16`, `i8`, `i16`, `m8`, `m16`, `sreg`,
  `short`, `near`, `far`), and the reference's numeric literals: `&HFF`,
  `1234h`, `0123456789$` (MASM's radix suffix), decimal, and the
  `zero prefix must be added to a HEX value` rule.
- **S3** — The reference's addressing: `[BX]`, `[SI]`, `[BP+SI]`,
  `[BX+DI]`, `[BP]` with `SS` as its default segment, `[disp16]`, the
  segment overrides `cs: ds: es: ss:` and `.cs: .ds: .es: .ss:`, and the
  two legality checks the reference made — `[BX] cannot go with [BP]` and
  `[SI] cannot go with [DI]`.
- **S4** — The operand types are checked the way the reference checked them:
  an 8-bit register and a 16-bit register do not match, a segment register
  and an immediate do not match, `CS` and `IP` cannot be the destination of a
  `MOV`, memory to memory is not allowed, and a port number is not an
  immediate. The thirteen checks are listed verbatim in `re/FINDINGS.md`.
- **S5** — The directives: `ORG`, `DB`, `DW`, `DD`, `EQU`, `LABEL`, `SEGMENT`,
  `END`, `PROC`/`ENDP`, `DUP`, `INCLUDE`, `RADIX`, `MACRO`/`ENDM`, and the
  build directives `#make_bin#`, `#make_com#`, `#make_exe#`, `#make_boot#`,
  `#start=…#`, `#mem=addr,bytes-…#` and the register initialisers
  `#cs= #ds= #es= #ss= #ip= #sp= #si= #di= #bp=`.
- **S6** — Macros expand, and a macro may call another; the reference
  reported a pass count and refused a recursive definition, so the assembler
  counts its passes and refuses a definition that would not terminate.
- **S7** — The errors are the reference's, verbatim where the reference
  printed one: `not enough operands for …`, `first operand can be AL or AX`,
  `second operand cannot be AL`, `segment registers cannot go together!`,
  `mem to mem`, `memory to memory is not allowed for 8086:`. A message that
  says which line and which instruction is worth more than one that does not.
- **S8** — The examples assemble: all eighty-five of them, and the bytes the
  assembler produces are the bytes the reference produced. The examples are
  local gold and are not committed; the goldens are.
- **S9** — A conditional jump whose target is out of the byte's reach is not
  refused: the reference replaces it with the opposite instruction and adds a
  big unconditional jump. Its own words: `re/extracted/app/version.txt`
  (v4.02) "short conditional jumps are replaced with the opposite instruction
  and one normal jump"; `documentation/asm_tutorial_07.html` "making total of
  5 bytes instead of just 2"; and `writebin.asm:65` "this instruction is
  assembled into OR CX, CX and two JMPs". The `70h`-`7Fh` row becomes the
  opposite opcode - `opcode ^ 1`, which is the opposite for every pair of
  that row - with a displacement of `+3`, and then `E9h` and the near
  displacement: five bytes. `JCXZ` becomes `OR CX,CX`, `JNZ` with a
  displacement of `+3`, and `E9h` and the near displacement: seven bytes.
  (`OR CX,CX` is `09h C9h`: the R/M field names `CX` as `001`, so the
  ModR/M byte is `11 001 001`. It is not `09h C8h`, which would be
  `OR AX,CX`.) The `LOOP` family keeps the refusal: the reference's table
  gives their companions, but the replacement for `LOOPE` and `LOOPNE` would
  decrement `CX` twice and test the wrong condition, and no example needs it.
- **S10** — The prefixes the source writes before the instruction are
  emitted as the bytes the guide's map gives them, in the order they were
  written: the repeat prefixes (`F3h` for `REP`/`REPE`/`REPZ`, `F2h` for
  `REPNE`/`REPNZ`), `LOCK` (`F0h`), and the segment overrides (`2Eh` CS,
  `36h` SS, `3Eh` DS, `26h` ES, which the map writes as `SEG CS:` and so
  on). Today the prefixes are parsed and thrown away, so `rep movsb`
  assembles to `A4h` without its `F3h`, and the gate cannot see it: it
  compares against a base that loses them too. The bytes come from the
  guide's own map and not from a list written out here, and the instruction
  grows by the bytes of its prefixes, so the layout has to settle again
  with them in it.

## Tasks

- **T1** — **DONE.** The crate (`crates/asm`, no dependencies) and the
  reader: the opcode map out of §1.3, read at compile time, into one form per
  opcode — the mnemonic and the operand form, verbatim. The reader also
  settled a question the plan had wrong: the map has **one cell per opcode**,
  sixteen opcodes to a row, not eight columns to an opcode. The manual's
  Table 4-13 has eight columns; the guide's transcription flattened them, and
  the `/digit` of a group lives in the guide's group tables, not in the grid.
  The group forms are T2's work.
- **T2** — **DONE, the ModR/M half.** The byte and its three fields, with
  the `REG` field naming the 16-bit registers in the 8086's order
  (`AX CX DX BX SP BP SI DI`), and the 8-bit field unable to reach
  `AH CH DH BH` — which the 8086 can name only through a register operand.
  **DONE, the group forms.** The three group tables of the document - Group
  1, Shift and Group 2 - read into ninety-six forms: six opcodes, four and
  two, each with eight digits. A group is chosen by the *operation* the
  source asked for, not by the digit: `ADD` in Group 1 is the digit whose
  cell says `ADD`, which is how the reference chose it too. The digit then
  goes in the `REG` field, so `ADD BL,1` is `80 C3 01h`.

  **DONE, the matcher.** A form from the document plus the operands the
  source gave, and the bytes. Which operand goes in the `REG` field and
  which in the `R/M` field is the instruction's business, not the field's,
  so the matcher decides it: the `r8`/`r16` operand always names `REG`,
  and the `r/m` one always names `R/M`. The forms that are not encoded
  yet — a group's `/digit`, and a memory operand until the addressing
  modes land — say so instead of guessing.
- **T3** — **DONE, the addressing modes.** A memory reference, taken
  apart: the base and the index, the displacement, the R/M field they name
  (Table 4-10's eight forms), the MOD that says how wide the displacement
  is, the direct form with no register at all, and the default segment:
  anything involving `SP` or `BP` is relative to `SS`, everything else to
  `DS`. The reference's two refusals are refused too — a base of `BX` with
  an index of `BP`, and `SI` with `DI`.
  **DONE, the reference's own syntax.** A reference as the source wrote
  it: `[BX+SI+4]`, `WORD PTR [1234h]`, `BYTE PTR DS:[BX]`. The size and the
  segment override come before the brackets, and a sign in front of the
  number belongs to the number: `BX-4` is BX and minus four. Still to
  come in this task: the matcher using all of it, so that an instruction
  with memory comes out as bytes.
  **DONE, the matcher uses it.** A memory operand brings its own MOD and
  its displacement: `MOV [BX+SI],CL` is `88 08h` and `MOV [BX+4],BX` is
  `89 5F 04h`. The R/M field names a register or a memory reference, and
  a memory reference is the one that brings the displacement.
- **T4** — **DONE, the literals, the line and the whole thread.** Four ways
  to write a number, all of them from the reference's own diagnostics:
  `&HFF`, `1234h`, `16$FF` (MASM's radix: the base, then the `$`, then the
  digits) and plain decimal. A hex value has to begin with a digit or it
  reads as a name, so `FFh` is refused and `0FFh` is not; and a value that
  will not fit in sixteen bits is refused rather than truncated. A source
  line, taken apart: the mnemonic, the operands as the source wrote them,
  and the prefixes that came before - the repeat prefixes, `LOCK`, and the
  segment overrides, which may carry a colon. An operand may hold a comma
  inside brackets, so the line splits on the commas that are not inside any,
  and a semicolon starts a comment. And the whole thread, end to end: a
  line's name, the form the document's table gives it, the operands, and the
  bytes - `MOV AX,BX` is `89 D8h`, `ADD BL,1` is `80 C3 01h`, `MOV [BX+SI],CL`
  is `88 08h`. A mnemonic can name many forms, so the operands pick the one;
  a group's cell names the operation rather than a form, so the group's own
  table is searched too.
- **T5** — **DONE, the type checks.** The reference's own words, one for
  each refusal it made: `8 bit and 16 bit register`, `16 bit and 8 bit
  register`, `16 bit register and 8 bit address`, `8 bit address and 16 bit
  register`, `8 bit register and 16 bit address (add 'b.' before ...)`,
  `16 bit address and 8 bit register (add 'b.' before ...)`, `second operand
  is over 8 bits!`, `cannot use segment register with an immediate value`,
  `segment registers cannot go together!`, `first operand cannot be an
  immediate value`, `CS cannot be modified directly (use far JMP or CALL)`,
  `IP cannot be modified directly (use JMP or CALL)`, `cannot get value of
  IP register (use POP after CALL)`, `wrong use of segment register` and
  `memory to memory is not allowed for 8086:`. The two wordings of a
  mismatch belong to the position: the first operand says it one way and
  the second says it the other. The checks that need no form - two segment
  registers, memory to memory, a segment with an immediate, `CS`, `IP` -
  come first, because their answer does not depend on which instruction the
  source meant; the width checks need the form, so they run against each
  candidate, and the complaint that counts is the one from the form that
  matched the operands.
- **T6** — **DONE, the directives and the program.** The reference's own
  list of them: `LISTING` `LABEL` `PROC` `END` `ENDS` `ENDP` `DUP` `FAR`
  `NEAR` `EQU` `ORG` `DB` `DW` `DD` `STACK` `NONE` `SEGMENT` `ASSUME`
  `MACRO` `ENDM` `COMMENT` `PAGE` `TITLE` `NAME` `INC`. Most of them matter
  to the assembler and not to the bytes: the segments, the procedures and
  the listing are the shape of the source, not of the program. The rest say
  where the program is (`ORG`), what it holds (`DB`, `DW`, `DD`), and what
  its names mean (`EQU`, `LABEL`, and the label written as `name:`). A
  program is assembled from its lines: the origin, the bytes, and the names
  with the addresses they are at. A constant is folded into the operand
  that names it.
  **DONE, the jumps to a label.** A program is walked twice: the first time
  the names are collected and the addresses counted, the second time the
  bytes are made, and by then a jump knows where it is going. A jump's size
  does not depend on where it goes, so the first walk can count it with a
  target of zero. `JMP label` is the near form and the conditional jumps
  are the short one, as the table gives them.
  **DONE, the macros.** `MACRO` and `ENDM`, with the names after the
  macro's name as its parameters. A call replaces them with the arguments,
  word by word - a whole word, never a part of a longer name. A macro may
  call another, and one that calls itself is refused with the reference's
  own words: "recursive MACRO definition is over 64".
- **T7** — **DONE for the examples; the goldens are not possible yet.** The
  eighty-five examples, and the goldens.
  **The gate.** `crates/asm/tests/examples.rs` reads the reference's own
  examples (local gold, gitignored) and assembles every one of them. It
  stands aside when they are not there, so the repository's own tests do not
  depend on files that are not in it. **All eighty-five assemble.** They did
  not at first: eighty-one did, and the four that did not were listed in the
  gate itself, each with what it needed, and
  `odd/research/examples-pending.txt` holds the same list with the line and
  the error. `4a613a8` fixed them, and that file says so now.
  **DONE, the four dialect defects.** They were not the dialect but four
  bugs, each of them found by reading the reference's own examples:
  a word's trailing edge is the **first** character of what follows it, so a
  macro parameter followed by a comma was never substituted; the reference
  writes a macro's end as `<name> ENDM`, the same shape as `<name> MACRO`,
  and reading `ENDM` as a whole line dropped the entire tail of every
  program that used the library's macros; `offset` is a **term** of an
  expression and not a whole operand, so `offset msg_end - offset msg` and
  `offset filename+2` are now read; and the `include` directive brings the
  library in textually, before the macros are read, with the file's own
  directory first and the caller's include directories after it.
  **DONE, the four that the reference itself rewrites.** `bin2dec.asm`,
  `micro-os_kernel.asm`, `mouse.asm` and `writebin.asm` each hold a
  conditional jump whose target is more than 127 bytes away. The reference
  does not refuse those: its own changelog says that "short conditional
  jumps are replaced with the opposite instruction and one normal jump", and
  its tutorial 07 says the same in prose - five bytes instead of two. The
  assembler now rewrites them the same way: the opposite opcode and a big
  unconditional jump for the `70h`-`7Fh` row, and `OR CX,CX` and two jumps
  for `JCXZ`. **All eighty-five examples assemble.** The layout is a fixed
  point reached over several walks, and the assembler refuses a program whose
  addresses do not settle. The `LOOP` family keeps the refusal, for the
  reason S9 gives.
  **Two more dialect defects, found by the same four.** `REP` was not a
  prefix (`rep movsb` parsed as the mnemonic `rep`), and a first word that
  already carried a colon was given another one, which lost the label of
  `nsp:mov [di-1], 0`. Both are fixed.
  **DONE, the prefixes.** The prefixes the source writes are now emitted as
  the bytes the guide's map gives them, in the order they were written: the
  repeat prefixes, `LOCK`, and the segment overrides. `rep movsb` is `F3h
  A4h` and not `A4h`. The bytes come out of the map - `REP/REPE/REPZ` is
  `F3`, `REPNE/REPNZ` is `F2`, the first `LOCK` is `F0`, and the overrides
  are the cells that say `SEG CS:` and so on - and not out of a list written
  here. The gate could not see this defect: it compares against a base that
  loses the prefixes too. Six examples carried one; the other seventy-nine
  are byte-identical to the base, and the eleven prefixed instructions are
  the eleven bytes the map gives. The dotted override (`.cs:`) was parsed
  as a label and lost; the recovered contract names it, so it is a prefix
  now.
  **The goldens are not possible yet.** The reference is a PE32 Windows
  program and there is no wine here, so its assembler cannot be run to
  produce the bytes to compare against. The gate is therefore "they
  assemble", and the byte-for-byte comparison waits for a way to run the
  reference.
- **T8** — **DONE, the build directives and the `.binf` content.** The
  assembler reads `#make_bin#`, `#make_com#`, `#make_boot#`, `#make_exe#`,
  `#mem=…#` and the register initialisers (including the `#AX`/`#BX`/
  `#CX`/`#DX` word forms the reference's template uses), accepts
  `#start=…#`, `#fasm#` and `#masm#` as directives that say nothing to the
  bytes, and refuses any unknown `#directive` with the reference's own
  `wrong assembler directive:` message. `Program` carries the output kind,
  the register initialisers and the parsed `#mem` writes; `Program::binf`
  renders the positional 19-line load-state file and its `MEM=` line.
  The output guards are the reference's: `#make_com#` needs `ORG 100h` and no
  stack segment,
  `#make_boot#` needs `ORG 7C00h` and defaults its load address to
  `0000:7C00h`, and `#make_exe#` refuses `ORG 100h`. `#make_exe#` is
  recorded but its DOS MZ header is not emitted yet; `#mem=` is parsed and
  written to the `.binf` but the frontends do not apply it to memory yet;
  no CLI command writes the `.binf` file because there is no build command
  in this tree, and output auto-selection (an `ORG 100h` turning into COM on
  its own) is not wired; only an explicit `#make_*#` sets the output. **Tests**: `crates/asm/tests/build_directives.rs` (12
  tests). **Evidence**: `cargo nextest run --workspace` 1071 of 1071,
  fmt and clippy clean; the 85-example gate still assembles all examples.

## Log
- **L9 (2026-10-21).** S9 verified against the reference's own words, and
  the one rule that had no test.
  **The rewrite was already in the tree** - it is commit `474aac2` - and the
  plan's L6 already records it. This round checked it against the reference
  rather than against itself: `version.txt` v4.02 ("short conditional jumps
  are replaced with the opposite instruction and one normal jump"), tutorial
  07 ("making total of 5 bytes instead of just 2"), and `writebin.asm:65`
  ("assembled into OR CX, CX and two JMPs") all match the implementation
  byte for byte.
  **The bytes.** The five-byte form at `A`: the opposite opcode (`opcode ^ 1`
  - the row's pairs are adjacent), `03h` (the opposite skips the three bytes
  below), `E9h`, and the `rel16` measured from the end of the `E9h`, which
  is five bytes after the jump began. The seven-byte form for `JCXZ`:
  `09h C9h` (`OR CX,CX`, out of the matcher - the R/M field names `CX` as
  `001`), `75h 03h` (`JNZ` over the big jump), `E9h` and its `rel16` from
  the end of the `E9h`.
  **The count pass.** The count walk calls the *same* `replacement()` the
  byte walk calls, so a jump whose target is known and out of reach counts
  five (or seven) bytes - not two. A target that is not known yet stays a
  **name** and is mapped to the instruction's own address, so the
  displacement is `-2` and in reach. That is load-bearing, and the
  counterfactual proves it: with a zero instead, `int21.asm` comes out
  three bytes longer and grows a rewrite the reference never makes, and the
  jump is rewritten (`75 03 E9 ...`) where it belongs as `74 7F`. The walks
  repeat until the names stop moving; the worst example needs four count
  walks (`MAX_PASSES` is 8), and a program that does not settle is refused.
  **The proof.** The byte walk rewrites exactly **fourteen** conditional
  jumps across the eighty-five examples - twelve of the five-byte form and
  two of the `JCXZ` form - and every one lands on the label its source
  jump names. A trap for the next reader: an instrumented count that does
  not separate the count walk from the byte walk reports **nineteen** sites,
  because the count walk sees a jump at a shifted address after an earlier
  rewrite moved it.
  **Still open** (all named before, none new): the `E9h` displacement is
  sixteen-bit signed and the reference past 32767 bytes is unknown; the
  glued form `cs:mov ax,1` is still refused; `PUSHA`/`POPA` diverge from
  the reference and move the distances a jump has to reach; and the goldens
  are still not possible, so the gate remains "they assemble" and not "the
  same bytes".


- **L8 (2026-10-21).** An independent verification of the assembler's three
  commits, and the correction of a number I wrote down wrong.
  **The verdict: it holds.** No blockers. Three advisories.
  **The method.** The gate compares the examples against a base that is wrong
  in the same way, so the verifier wrote its own probes: it marked every
  source-level conditional jump in a copy of every example with a label, read
  each jump's address out of the program, and checked the encoding of all
  **284** conditional jumps itself. Two hundred and seventy are in reach -
  two bytes, the canonical opcode, landing on their label - and **fourteen**
  are rewritten, each with the opposite opcode, the `+3` displacement, the
  `E9h`, and the `E9`'s displacement landing exactly on the label it
  replaced. A whole-byte scan found no rewrite-shaped site that was not at a
  marked address. The differential was rebuilt from scratch at every commit:
  the 79 examples without a prefix are byte-identical, the six with one
  differ by the eleven prefix bytes and by the displacements that move
  because the addresses moved, and `string.asm` went from **zero bytes** to
  234 - the `ENDM` fix, and a program the gate had been calling a pass.
  **The correction.** L6 said "all nineteen replacements"; the verified count
  is **fourteen** (twelve of the five-byte form and two of the `JCXZ` form).
  The number came from a report that had not counted the way the verifier
  counts, and the difference matters: nineteen was a claim about the bytes
  that nobody had checked. The verifier's probes are now the repository's
  tests (`crates/asm/tests/prefix_bytes.rs` and
  `crates/asm/tests/jump_rewrite_bytes.rs`), so the claim is pinned.
  **The two advisories that are not already open.** The glued form
  `cs:mov ax,1` is still refused - pre-existing, identical at every commit,
  and already named in L7. And `lock lock xchg ax,bx` gives `F0h F0h`: the
  map's second `LOCK` cell is `F1h`, so a second `LOCK` is not the same
  byte as the first. No example writes two `LOCK`s, and S10 names `F0h`,
  so the assembler does what the spec says; the map's `F1h` cell is a hole
  of its own.

- **L7 (2026-10-21).** S10, the prefixes, and the hole the gate could not
  see.
  **The defect.** The prefixes were parsed and thrown away: `rep movsb`
  assembled to `A4h` without its `F3h`, and `repe cmpsb` to `A6h` without
  its `F3h`. Six of the eighty-five examples carried a prefix - eleven
  instructions in all - and every one of them had the wrong bytes. The gate
  could not see it, because the gate compares against a base that loses the
  prefixes too: the defect is invisible to a differential check against
  itself, and only a differential check against a *correct* assembler would
  catch it.
  **The bytes come from the map.** `REP/REPE/REPZ` is `F3`, `REPNE/REPNZ` is
  `F2`, the first `LOCK` is `F0` (`F1` is the same prefix a second time),
  and the segment overrides are the cells that say `SEG CS:`, `SEG SS:`,
  `SEG DS:` and `SEG ES:`. Nothing is written out in the assembler, which is
  S1's promise kept a second time.
  **A prefix moves the opcode.** So the instruction's size grows, the count
  pass counts it for free (it takes the size from the bytes it assembles),
  and a jump's displacement has to be measured from the **opcode's** address
  and not from the line's - which is also where the out-of-range
  replacement of L6 measures from now.
  **The proof.** Seventy-nine of the eighty-five examples are byte-identical
  to the base commit; the six that changed are exactly the six that carry a
  prefix, and the byte-level diff shows eleven insertions - one per prefixed
  instruction - and nothing else that is not a displacement.
  **The layout got easier.** The worst case is now four count walks where
  the base needed five, because a prefixed instruction is longer and pushes
  the addresses it does not reach.
  **Still open.** The glued form `cs:mov ax,1` - a segment override with no
  space - is still mangled by `label_first()`, and it is mangled in the base
  too; no example uses it, and it is a parsing change and not an emission
  one. `PUSHA`/`POPA` carry the prefix but the reference's own expansion
  does not (L5's divergence). The `E9h` displacement is still sixteen-bit
  signed, and the reference past 32767 bytes is unknown.

- **L6 (2026-10-21).** S9, the reference's own workaround for a jump that is
  too far, and the count pass that it forces.
  **The rule, from the reference's files.** `version.txt` (v4.02): "short
  conditional jumps are replaced with the opposite instruction and one normal
  jump". Tutorial 07: "making total of 5 bytes instead of just 2", and
  `writebin.asm:65`: "this instruction is assembled into OR CX, CX and two
  JMPs". So the `70h`-`7Fh` row becomes the opposite opcode (`opcode ^ 1`,
  which is the opposite for every pair of that row) with a displacement of
  `+3` and then `E9h`; and `JCXZ` becomes `OR CX,CX`, `JNZ` and `E9h`.
  `OR CX,CX` and `JNZ` are built by the assembler's own matcher, not written
  by hand - and that is what caught the mistake in S9's own text: `OR CX,CX`
  is `09h C9h`, because the R/M field names `CX` as `001`, and the `09h C8h`
  I had written would have been `OR AX,CX`.
  **The count pass.** A jump's size now depends on how far its target is, so
  the walk that counts the addresses has to know the size the walk that makes
  the bytes will produce. Two things make that work: a target the program has
  not declared yet stays a **name** in the count walk instead of becoming a
  zero (a zero would be a guess, and the guess would go through the range
  check), and the walks repeat until the names stop moving - five passes at
  the most for the examples, where the base needed three, because every
  replacement is three bytes longer and can push a later jump out of reach as
  well. A program whose addresses do not settle is refused.
  **The proof.** The 81 examples that already assembled are byte-identical to
  the base commit; only the four that now assemble differ, and their
  fourteen rewrites (twelve of the five-byte form and two of the `JCXZ`
  form) land exactly on their own label.
  **Still open.** The prefixes are parsed but never emitted: `rep movsb`
  assembles to `A4h` without the `F3h`. It is pre-existing, and emitting the
  prefix would change the bytes of five other examples, so it is its own
  unit. The `E9h` displacement is sixteen-bit signed, and the reference's
  behaviour past 32767 bytes is unknown.

- **L5 (2026-10-20).** Four bugs, not four dialects, and one wrong
  premise of mine that the reference's own files settled.
  **The bugs.** (1) `macros::replace_word` tested the **last** character of
  the rest of a line where a word's trailing edge is the **first** one, so
  a macro parameter followed by a comma was never substituted -
  `s_dcl DB sdat, 0` kept its parameter. (2) `ENDM` was read as a whole
  line, while the reference writes `<name> ENDM` the way it writes
  `<name> MACRO`; every line after a macro definition was therefore dropped
  from the program, which is why `writebin.asm` had no `clear_screen` and
  why `string.asm` assembled to **zero bytes** while the gate called it a
  pass. (3) `offset` is a term of an expression and not a whole operand, so
  the whole-operand shortcut swallowed `offset msg_end - offset msg` before
  the expression reader ever saw it. (4) There was no `include` at all; it
  is textual, it happens before the macros are read, and it looks in the
  file's own directory first and in the caller's include directories after.
  **The premise.** I had read the reference's binary and found its message
  "conditional jump is out of range: allowed values are from -128 to 127",
  and concluded that the four examples with an out-of-range conditional jump
  do not assemble in the reference either. The reference's own changelog
  (`re/extracted/app/version.txt`, v4.02) says the opposite: "automatic
  workaround for short relative jumps updated, to overcome jump limit of
  +/-127 bytes, short conditional jumps are replaced with the opposite
  instruction and one normal jump"; `documentation/asm_tutorial_07.html`
  says the same in prose, "making total of 5 bytes instead of just 2"; and
  `documentation/compiler.html` calls the error a bug of an older
  single-pass compiler. `writebin.asm:65` says it outright: "this
  instruction is assembled into OR CX, CX and two JMPs". The message is in
  the binary and the binary does not use it that way. The four refusals are
  ours, not the reference's, and the rewrite is T7's next unit.
  **A divergence worth naming.** `PUSHA`/`POPA` are emitted as the seven
  instructions they stand for (T6's decision: the 8086 has neither), while
  the reference emits `60h`/`61h`; our layout is therefore twelve bytes
  longer per expansion, which moves the distances a jump has to reach and
  will matter when the goldens arrive.

- **L4 (2026-10-20).** The dialect of the reference's own assembler, read
  out of its 85 examples and its macro library, and the places where the
  1979 print and the chip disagree.
  - The reference writes a macro as `PUTC MACRO char`: the **name comes
    first** and the word `MACRO` follows it. The guide's group tables
    carry the operation with a slash (`SHL/SAL`), so a name has to be read
    as a set, not as one word.
  - A label may stand where the instruction goes, with the instruction
    after it (`str1 db 'abc'`), and the label may be written with or
    without a colon.
  - `LOCAL` names the labels that belong to one expansion, and each
    expansion needs its own.
  - A name on its own is an address (`mov m, al` is the address of `m`),
    and `offset <label>` asks for that address as a value.
  - **The 8086's 8-bit R/M field reaches all eight byte registers, and the
    1979 print says otherwise.** The captures from a real P80C86A-2 show
    `88 F4` running `MOV AH,DL`, whose ModR/M byte has `100` in the R/M
    field. The guide's legend still says "AH, CH, DH and BH are reachable
    only through r8"; the print is what is wrong here, and the chip wins.

- **L3 (2026-10-19).** A false alarm, caught before it cost anything: the
  guide's row `60` of §1.3 looks like a copy of its row `70`, and the
  assembler duly gave `JE` the opcode `64h`. But the guide is right and the
  hardware agrees: the captures of a real P80C86A-2 show `60h` running `JO`
  (the IP moves by two and then by the displacement), and the guide's
  footnote ‡8 says why - the microcode for the conditional jumps runs for
  the whole bit pattern `011?????`, so `60h`-`6Fh` alias `70h`-`7Fh`, and
  Table 4-13 prints them as `(not used)`. The emulator's decoder has known
  this all along (`crates/core/src/exec.rs`: "they alias `70`-`7F`").
  What was wrong was the assembler, which took the alias for the canonical
  opcode; it now writes `74h`, the opcode people write, and the alias row
  is left out of the candidates.

- **L2 (2026-10-19).** The bet of S1 was checked before anything was
  written: §1.3 was parsed as a table and the shape of it measured. Sixteen
  opcode rows, sixteen cells in each, ninety-five distinct operand forms,
  and **no cell that would not parse**. The table is regular enough to be
  read by a program, which is what S1 needs; the cost of the parser is a
  known cost now rather than a hope.

- **L1 (2026-10-19).** The maintainer chose the assembler after the device
  bus closed. The design that this document settles, and that the next
  session should not re-litigate: **the assembler reads the same document
  the emulator is checked against**. §1.3 is the opcode map, transcribed
  from the manual; the flag contract already reads §1.4 at compile time;
  so the assembler can read §1.3 the same way, and the instruction table
  exists once in the project instead of twice. The cost is a parser for
  the table's prose, and the benefit is that an assembler bug and a
  transcription bug cannot both be true and cancel out.

- **L9 (2026-11-10).** The debt this plan left, closed — and one of the
  four items closed by evidence instead of by code.
  - **The glued form `cs:mov ax,1` was worse than refused.** The plan said
    it was "mangled by `label_first()`", and the single-line assembler
    turned it into `B8h 01h 00h` — the segment override **silently
    dropped**, so the program read `DS:` where it wrote `CS:`. The program
    assembler refused the line instead. The cause was two-fold: the parser
    read `cs:mov` as a label named `cs` with the instruction `mov`, and
    `label_first` added a **second** colon to it, because `CS` is in the
    list of names a line may begin with. Both are fixed (`21099ac`): the
    word is taken apart in the prefix's own place, and a word that
    already carries a colon is left alone. The same colon appears inside
    the *operand* of the reference's own examples (`mov cs:temp1, si`),
    and that one is the operand's own segment: it is left alone.
  - **`PUSHA` and `POPA` were a word short each way** (`d7c1cd8`). The
    reference's own documentation gives the algorithm
    (`re/docs-txt/8086_instruction_set.txt`): eight pushes — `AX CX DX BX
    SP BP SI DI` — and eight pops, with the `SP` popped in the fourth
    place and ignored. This assembler wrote seven of each, so the `SP` was
    never on the stack, and a `POPA` on its own left the stack two bytes
    off. The comment that said no sequence of pushes can leave the original
    `SP` on the stack was half right, and the correction is in the code:
    `PUSH SP` puts a word on the stack, but the chip pushes the pointer it
    has **already decremented** (the rule `f3a216f` settled), so the word
    is `SP-2` and not the original pointer the document's own sentence
    names. The document's algorithm block does not reach the original
    pointer either: `PUSH SP` is the only push of the stack pointer an
    8086 has, and it pushes the decremented one. Reaching the original
    would take a scratch word in memory — `MOV [scratch],SP` and
    `PUSH [scratch]` leave the flags alone — and an assembler has no
    scratch word to spend. The document's algorithm block is reachable,
    and that is what this writes. The word the fourth pop discards lands
    in `AX`, which is the register written last, so the last pop puts
    `AX` back — and `POP` writes no flag, as the document says.
  - **The second `LOCK` needed no code: the reference's own string
    decides it.** The map has two `LOCK` cells (`F0h` and `F1h`, the
    latter being "a second LOCK" in the guide's footnote), and the plan
    said the assembler writing `F0h` twice was "a hole of its own". The
    reference's binary carries the string **`LOCK-OPCODE:F0`**
    (`re/FINDINGS.md`), so its own assembler writes `F0h` for a `LOCK`,
    twice over, exactly as this one does. The item is closed by evidence.
  - **The register initialisers were dropped as if they were comments**
    (`ed2e4b6`). The reference writes the state a program starts in as
    `#cs=1234#` and the rest, and writes them into the `.binf` file
    beside the binary; three of its own examples declare one. A line that
    starts with `#` is not code, so they were thrown away and the programs
    ran in the wrong state. They are read now, and the runner starts the
    machine there. The load segment and the load offset are `CS` and `IP`
    in the other direction, in the reference's own words: "if
    LOAD_SEGMENT and LOAD_OFFSET are not defined, then CS and IP values
    are used and vice-versa". The values are hex, as the `.binf` file's
    own words are, and a value that is not a number is a refusal rather
    than a state that is quietly lost.
  - **And the length table got the three families it was missing**
    (`9e2252b`): `8F`, `C4`/`C5` and `FF /2`–`FF /5`, fourteen rows, 191
    encodings in all. The indirect calls and jumps needed what the gate
    did not have: their length is not in `IP`, which is where they went.
    The near call is measured through the return address it pushes, and
    the jumps through the address the pointer was read from.
  - **Still open.** The `E9h` displacement is sixteen-bit signed and the
    reference past 32767 bytes is unknown; the goldens are still not
    possible, so the gate remains "they assemble" and not "the same
    bytes"; and the build directives — `#make_bin#`, `#make_com#`,
    `#mem=...#` and the `.binf` file itself — are not written yet. **Two
    more the verification found, both outside this unit's scope:**
    - **The operand's own segment override is parsed and dropped.**
      `crates/asm/src/addressing.rs` reads the segment of a memory operand
      and throws it away: `mov cs:temp1, si` assembles to `89 36 00 01h`,
      with no `2Eh` in front. The reference's own documentation says the
      manual attachment of the segment is "required by emu8086 when data is
      in segment other then DS", and three of its examples write it. The
      bytes are wrong: the program reads and writes `DS:` where it wrote
      `CS:`. It was wrong before this unit too.
    - **An unknown `#directive=` is ignored in silence.** The reference
      refuses one with "wrong assembler directive:".

- **L10 (2026-11-10).** The operand's own segment override — the defect
  the verification of L9 found, and one this plan had not named.
  **The defect.** `crates/asm/src/addressing.rs` read the segment of a
  memory operand and threw it away — `let _ = segment;` — and the
  assembler's operand put `segment: None` in its place. The bytes came out
  without the prefix: `mov cs:temp1, si` assembled to `89 36 00 01h`, with
  no `2Eh` in front, and the program read and wrote `DS:` where the source
  wrote `CS:`. Three of the reference's own examples write it (`mov
  cs:temp1, si`, `MOV CS:make_minus, 0`, `call far es:[bx]`), and the
  reference's own library does three times over (`MOV AL, CS:[SI]`).
  **Why the reference emits it.** Its own documentation says the manual
  attachment of the segment is "required by emu8086 when data is in segment
  other then DS" (`re/docs-txt/compatibility.txt`): the reference honours
  it, and its library's macros need it.
  **The fix.** The segment is carried from the parser to the operand, and
  the byte is the one the guide's own map gives it — the same cell the
  prefix form of the override uses. The dotted form (`.cs:`) is read
  against an operand as well.
  **Where the byte goes.** After the prefixes the line carries, the way
  the source writes it: the segment is part of the operand, and the prefix
  form of the same override puts its byte after the others too. An earlier
  version of this entry said the override goes in front, so that a `LOCK`
  would stay next to the instruction it locks; that justification is not
  evidenced in this repository — the guide says the segment and the repeat
  latches are independent, and the core's own tests say the order of the
  prefixes never changes the outcome.
  **A claim of this entry that was wrong, and is withdrawn.** It also said
  that the segment as a word of its own (`CS [BX]`) was no longer
  unreachable. It is: `addressing::parse` reads the "name and index" form
  (`num1[bx]`) before it reads the segment, so `CS [BX]` is a label named
  `CS` and never an override. The word form is not in the reference's
  dialect either — its own documentation writes the segment with its colon
  (`CS:[BX]`) — so nothing is changed for it; the claim is what was wrong.
  **The proof.** A differential against the base, example by example: 82 of
  the 85 finish in exactly the same state, and the three that do not are
  the ones whose result depends on the segment — the `far_call` example's
  own `call far es:[bx]`, `sort.asm`'s own `CS:make_minus` and `CS:ten`,
  and `self_modifying_code.asm`'s own `es:[40h]`, whose patched address
  moves by the extra byte. Their behaviour changed because the override is
  honoured now, which is what the reference does.

- **L11 (2026-12-19).** T8, the build directives. `crates/asm/src/program.rs`
  now parses the `#…` lines in one place (`directives_of`) instead of
  ignoring every line without a register name. `Program` gains `output`,
  `memory` and `binf()`. The `#mem=` form follows `compiler.txt` and
  `default.binf`: physical `nnnn` or logical `nnnn:nnnn`, hex bytes with
  whitespace ignored, entries separated by `-`. The `.binf` writer follows
  `default.binf`'s positional order of 19 lines and appends `MEM=` when
  there are writes. Defaults are the documented ones plus the project's
  existing `SP=FFFE`; the first output directive wins (the reference's
  `first output type directive` message). The reference's guards are
  implemented with its own words. `#make_exe#` is recognised and recorded
  only; its MZ header and the frontends' application of `#MEM=` remain
  open, as does writing the `.binf` from an actual build command (none
  exists yet). Evidence: 12 new tests in `crates/asm/tests/build_directives.rs`,
  1071 of 1071 workspace tests, fmt and clippy clean, and the 85 examples
  still assemble. A `#start=…#` directive is accepted and ignored; it
  names a reference device this tree does not run.

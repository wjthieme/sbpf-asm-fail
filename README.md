# sbpf-asm-fail

Minimal [sBPF](https://github.com/solana-labs/rbpf) assembly program that **always fails** any transaction that invokes it. The entrypoint loads a non-success return value into `r0` and `exit`s, so the runtime surfaces an instruction error and the transaction does not commit.

Use this when you need a deliberately failing on-chain program (for example to exercise error handling or to block certain instruction paths) without pulling in the Rust `entrypoint!` stack.

This repo is heavily inspired by [deanmlittle/sbpf-asm-noop](https://github.com/deanmlittle/sbpf-asm-noop): the same assembly + minimal linker-script approach to tiny sBPF binaries, adapted here to always return a failing exit instead of a no-op success.

## Build

Requires the Solana platform LLVM toolchain (same layout as the [Makefile](Makefile): `clang` / `ld.lld` under `SOLANA_SDK`).

```bash
make          # produces deploy/fail.so
make clean    # removes build artifacts (not deploy/)
```

## Tests

[LiteSVM](https://github.com/LiteSVM/litesvm) integration tests load `deploy/fail.so` and assert that a simple invoke returns `InstructionError::Custom(1)`.

```bash
make test     # builds fail.so, then runs cargo test (see test/lib.rs)
```

Or, after building the `.so` yourself:

```bash
cargo test
```

## Deploy

```bash
make deploy   # creates deploy/fail_keypair.json if missing
```

Deploy `deploy/fail.so` to the program id derived from that keypair (or your own) using your usual Solana CLI / workflow.

## Implementation notes

The program is linked with a stripped-down linker script (single `PT_LOAD`, discarded debug/symbol sections) to keep the `.so` small, similar in spirit to hand-optimized sbpf examples. Adjust `src/fail.s` if you need a different custom error code (the tests currently expect `Custom(1)`).

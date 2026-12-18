# Sandy Bridge / Ivy Bridge instruction compatibility in AURA

AURA's pre-Haswell translator is implemented in `apps/larp/src/ivy_bridge.rs` and `apps/larp/src/ivy_bridge_rewriter.rs`.

## Runtime integration

The launcher checks host CPU feature bits with CPUID and rewrites mapped PE executable sections before the title starts executing. The run path invokes the translator for the main executable and loaded DLL images. A host that supports every feature covered by the translator skips rewriting.

## Features handled

The rewriter detects unsupported instructions using iced-x86's instruction metadata and CPU-specific feature flags. It handles AVX2 integer/permutation operations, FMA, BMI1/BMI2, LZCNT/TZCNT, F16C conversions, MOVBE, CLZERO, CLWB, MONITORX and MWAITX.

Translation strategies include:
- exact-size in-place substitutions where possible;
- nearby code-slab trampolines for expansions;
- safe fusion of short unsupported instructions with neighboring instructions;
- short branch islands where a rel32 patch will not fit;
- registered UD2 fallback traps for instructions that cannot safely be rewritten.

Trampolines relocate RIP-relative memory operands and preserve stack-relative addressing. Direct branch targets and PE function boundaries are tracked so the planner avoids overwriting entry points.

## Build and validation

The Windows CI workflow builds the complete release workspace for `x86_64-pc-windows-msvc`, runs workspace tests while skipping native JIT execution tests on hosted CI, then packages the launcher as `dist/aura.exe`.

A successful CI build confirms compilation and unit tests; it does not prove that a specific game reaches gameplay on a Sandy Bridge machine. Runtime validation must be done on the target hardware and should include translator logs and the first exception's instruction address.

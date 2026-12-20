Target Flash / RAM Size Reducers

lto = true
    - Where to Put It: [profile.release] in root Cargo.toml
        - What It Does: (Link-Time Optimization) tells rustc and rust-lld to delay final machine-code generation until link time, merging the LLVM intermediate representation (bitcode) of every crate (core, compiler_builtins, into one unified program before optimizing.


opt-level = "z" (or "s")
    - Where to Put It: [profile.release] in root Cargo.toml
        - What It Does: Optimizes aggressively for minimal instruction count ("z" disables loop unrolling and auto-vectorization even more strictly than "s").

codegen-units = 1
    - Where to Put It: [profile.release] in root Cargo.toml
        - What It Does: Forces rustc to compile the entire crate as one LLVM module instead of 16 parallel chunks, unlocking maximum cross-function optimization and dead-code elimination.

-Z location-detail=none
    - Where to Put It: rustflags in .cargo/config.toml
        - What It Does: Strips all file:line:col Location structs and filename strings from .rodata (when not using panic_immediate_abort).

-C linker-plugin-lto (optional)
    - Where to Put It: rustflags in .cargo/config.toml
        - What It Does: Allows rust-lld to merge identical read-only constants (.rodata string/constant deduplication) and identical functions (ICF) at link time.

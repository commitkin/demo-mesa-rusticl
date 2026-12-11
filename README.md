# Mesa Rusticl and the September 2026 bindgen regression

This focused Cargo test regenerates Rust bindings from Mesa's complete Gallium `p_state.h`, compiles them and exercises the staging and immutable setters used by Rusticl. [Upstream report](https://github.com/rust-lang/rust-bindgen/issues/3454) · [Upstream fix](https://github.com/rust-lang/rust-bindgen/pull/3455)

## Production result

The Commitkin GitHub App recorded one passing named test on the base. Both candidate attempts regenerated the setter and rustc reported E0605 at `rusticl_mesa_bindings.rs:1348:28`. The artifact digest matched the installed digest on all three attempts, and the same dependency fingerprint appeared on all three. The fixed producer compiled and executed both setter calls. The comparison and controls used consumer commit `7edae9a08084f0d436ac8499b51755de239f007c`, Rust 1.98.1 and Clang/libclang 16.0.6 on Linux x86-64. [Demo PR](https://github.com/commitkin/demo-rust-bindgen/pull/1) · [Production App check](https://github.com/commitkin/demo-rust-bindgen/pull/1/checks?check_run_id=150182977488) · [Downstream job](https://github.com/commitkin/demo-mesa-rusticl/actions/runs/48841664317/job/150183001649) · [Compiler log](replay/production.log) · [Control logs](replay/controls.log) · [App identity and revisions](replay/production-check.json)

To reproduce either main comparison arm, use the Docker build command below, then run one of these commands from the repository root. Each one starts a new container.

```sh
docker run --rm --platform linux/amd64 -v "$PWD:/source:ro" mesa-toolchain bash /source/replay/fixed.sh a1ad637127ac7d39d4338310fb59843dee95e192 0.72.0
docker run --rm --platform linux/amd64 -v "$PWD:/source:ro" mesa-toolchain bash /source/replay/fixed.sh e43f9652fc73e0508ed38731890bbeccd7664fb4 0.72.0
```

## Where the setter comes from

Mesa revision `c3b008c1ba01d455351b762253ef44c3ca19653f` is the reporter's checkout. The reported x86-64 Linux configuration enabled radeonsi, Rusticl and LLVM with `meson setup build -Dgallium-drivers=radeonsi -Dgallium-rusticl=true -Dllvm=enabled`. Its Ninja targets generate `rusticl_mesa_bindings.rs` and compile `libmesa_rust_gen.rlib`. The Rusticl wrapper includes Gallium's `pipe/p_state.h`. Inside `struct pipe_resource`, a four-bit compression field precedes the four-bit `enum pipe_resource_usage usage`. The type-specific `--bitfield-enum pipe_resource_usage` makes the Rust type a newtype despite the shared `--default-enum-style rust`. An `as` cast of that newtype to `u32` fails. [Mesa target and flags](mesa/src/gallium/frontends/rusticl/meson.build) · [C wrapper](mesa/src/gallium/frontends/rusticl/rusticl_mesa_bindings.h) · [C field](mesa/src/gallium/include/pipe/p_state.h) · [C enum](mesa/src/gallium/include/pipe/p_defines.h) · [Rusticl calls](mesa/src/gallium/frontends/rusticl/mesa/pipe/screen.rs)

## What runs

`cargo test --test rusticl` links the selected producer crate, calls the actual bindgen CLI parser and generator, then invokes rustc on the resulting file in a new empty temporary directory. The executable uses the unchanged `ResourceType` declaration and `apply` implementation extracted from Mesa's `screen.rs`. The demo supplies the main function and checks both values through the generated getter. Fresh generation, compiler success and both runtime assertions are required for a pass. [Cargo test](tests/rusticl.rs) · [Executable](replay/exercise.rs)

The harness uses the Gallium header and its header dependencies byte-for-byte. Its one generated C include, `generated/util/format/u_format_gen.h`, is the output of Mesa's format table generator with the checked-in YAML and PyYAML 6.0.3. To reproduce it run `python3 mesa/src/util/format/u_format_table.py mesa/src/util/format/u_format.yaml --enums`. The copied Meson files and Rusticl wrapper document provenance. The harness selects the resource type and required constants, retains the applicable Rusticl flags, targets Linux with the include roots and C definitions listed in the argument file, and selects prettyplease for stable diagnostic lines. This command covers the generated Gallium binding and two consumer calls. A full Meson/Ninja Mesa build also generates and links other Rusticl, LLVM, and graphics-driver targets. [Exact arguments](replay/bindgen.args) · [Toolchain image inputs](replay/Dockerfile) · [Cargo lock](Cargo.lock)

## Producer revisions

Issue 3454 identifies `01d65d9`. Its exact parent `9098393` already emits the invalid cast. The production comparison therefore uses the first commit that changed this setter from transmute to a cast, `a502187`, and its immediate passing parent `0408333`. PR 3455 reverted both `a502187` and `01d65d9`. [Introducing diff](https://github.com/rust-lang/rust-bindgen/commit/a502187aa552e8edcaba07c84fc3744cf36550a2) · [Exact-parent production verification](https://github.com/commitkin/demo-mesa-rusticl/actions/runs/48840407375/job/150178528412)

| Arm | Upstream rust-bindgen revision | Standalone producer |
| --- | --- | --- |
| Passing base | `04083330e4c05670ab175e9d05b4e375b3d47b5f` | [a1ad637](https://github.com/commitkin/demo-rust-bindgen/commit/a1ad637127ac7d39d4338310fb59843dee95e192) |
| First bad setter | `a502187aa552e8edcaba07c84fc3744cf36550a2` | [e43f965](https://github.com/commitkin/demo-rust-bindgen/commit/e43f9652fc73e0508ed38731890bbeccd7664fb4) |
| Parent of the commit named in issue 3454 (already fails) | `9098393b8da1f53c6d353de7f5903180b3a1f8bb` | [93ac88e](https://github.com/commitkin/demo-rust-bindgen/commit/93ac88ef9c5d9c9b5ca03098029476df9854d495) |
| Commit named in issue 3454 (fails) | `01d65d946ca11c77b1c2074404412499c16287f6` | [79b66c7](https://github.com/commitkin/demo-rust-bindgen/commit/79b66c73e26928d9c3f6b403e298abea83ee42a7) |
| Fixed | `4348523dc31f872b1e1e363100b211cd30e7e1ae` | [5c70e89](https://github.com/commitkin/demo-rust-bindgen/commit/5c70e891ebb208e4fd6e9cc37a96014f420dba78) |

The standalone packages copy the upstream `bindgen/` library, preserve its source, version and BSD license, expand the Cargo workspace dependency, lint, edition and MSRV settings, and bring the workspace README into the crate. The base and candidate manifests spell one accented author character with a TOML Unicode escape, preserving the author string for registration. All four pre-release revisions declare version 0.72.0. The merged fix declares 0.73.1. The consumer locks the published baseline for discovery and includes shlex 2 for the development snapshots. Commitkin replaces the registry bindgen with the actual packaged PR revisions. [Upstream source](https://github.com/rust-lang/rust-bindgen/commit/01d65d946ca11c77b1c2074404412499c16287f6)

## Fixed control

On Linux amd64, from this repository's root:

```sh
docker build --platform linux/amd64 -t mesa-toolchain - < replay/Dockerfile
docker run --rm --platform linux/amd64 -v "$PWD:/source:ro" mesa-toolchain bash /source/replay/fixed.sh
```

Mesa sources retain their original copyright notices and licenses. The reconstructed harness is MIT licensed. [Mesa licensing](mesa/docs/license.rst) · [Harness license](LICENSE)


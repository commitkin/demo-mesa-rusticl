use std::{env, fs, path::Path, process::Command};

#[test]
fn compile_and_run_pipe_resource_usage() {
    // Cargo runs the test with the consumer directory as cwd. A fresh directory
    // makes it impossible for an old binding or executable to satisfy this test.
    let target = env::temp_dir().join(format!("rusticl-usage-{}", std::process::id()));
    fs::create_dir(&target).unwrap();
    let generated = target.join("rusticl_mesa_bindings.rs");
    let args = ["bindgen", "mesa/src/gallium/include/pipe/p_state.h"]
        .into_iter()
        .chain(include_str!("../replay/bindgen.args").lines())
        .map(str::to_owned);
    let (builder, _, _) = bindgen::builder_from_flags(args).unwrap();
    println!("libclang: {}", bindgen::clang_version().full);
    builder.generate().unwrap().write_to_file(&generated).unwrap();
    let bindings = fs::read_to_string(&generated).unwrap();
    assert!(bindings.contains("pub struct pipe_resource_usage("));
    let setter = bindings.lines().enumerate()
        .skip_while(|(_, line)| !line.contains("pub fn set_usage("))
        .take(5)
        .map(|(index, line)| format!("{:>5} | {line}", index + 1))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(setter.contains("val: pipe_resource_usage"), "{setter}");
    println!("Generated setter:\n{setter}");

    let screen = include_str!("../mesa/src/gallium/frontends/rusticl/mesa/pipe/screen.rs");
    let start = screen.find("#[derive(Clone, Copy, PartialEq, Eq)]\npub enum ResourceType").unwrap();
    let end = screen[start..].find("\npub struct ScreenVMAllocation").unwrap();
    fs::write(target.join("resource_type.rs"), &screen[start..start + end]).unwrap();
    fs::copy(Path::new("replay/exercise.rs"), target.join("exercise.rs")).unwrap();
    let compiled = Command::new("rustc").current_dir(&target)
        .args(["--edition=2021", "--error-format=short", "exercise.rs", "-o", "exercise"])
        .output().unwrap();
    if !compiled.status.success() {
        panic!("rustc exercise.rs failed compiling fresh Mesa bindings:\n{setter}\n{}",
               String::from_utf8_lossy(&compiled.stderr));
    }
    assert!(Command::new(target.join("exercise")).status().unwrap().success());
    println!("Compiled the generated setter and ran Mesa's staging and immutable usage calls.");
    fs::remove_dir_all(target).unwrap();
}


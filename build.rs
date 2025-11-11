
fn main() {
    println!("cargo:rerun-if-changed=src/concurrent_things/atomics/atomic-nasm.asm");

     let status = std::process::Command::new("nasm")
        .arg("-f")
        .arg("win64")
        .arg("src/concurrent_things/atomics/atomic-nasm.asm")
        .arg("-o")
        .arg("src/concurrent_things/atomics/atomic-nasm.obj")
         .spawn()
        .expect("Failed to compile assembly");

    println!("cargo:rustc-link-search=native=./src/concurrent_things/atomics");
    println!("cargo:rustc-link-arg=src/concurrent_things/atomics/atomic-nasm.obj");
}
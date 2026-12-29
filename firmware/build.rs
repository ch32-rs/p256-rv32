fn main() {
    // No defmt/RTT in this project: only the linker script is needed.
    println!("cargo:rustc-link-arg-bins=-Tlink.x");
}

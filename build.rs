fn main() {
    println!("cargo:rustc-link-arg-bin=hsnxos=-nostdlib");
    println!("cargo:rustc-link-arg-bin=hsnxos=-static");
    println!("cargo:rustc-link-arg-bin=hsnxos=-Tlinker.ld");
    println!("cargo:rerun-if-changed=linker.ld");
}

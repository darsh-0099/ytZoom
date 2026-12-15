fn main() {
    println!("cargo:rerun-if-changed=src/trace.c");
    cc::Build::new().file("src/trace.c").compile("trace");
}

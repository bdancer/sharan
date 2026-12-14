//! Measures the library on the phone, see bench.rs.
#[cfg(target_os = "linux")]
mod bench;

#[cfg(target_os = "linux")]
fn main() -> bench::Res {
    bench::main()
}

#[cfg(not(target_os = "linux"))]
fn main() {}

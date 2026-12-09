use std::fs;
use std::process::Command;

use windows_bindgen::Bindgen;

#[test]
#[cfg_attr(
    target_arch = "x86",
    ignore = "spawning rustfmt from 32-bit processes fails on Ubuntu 26.04 runners"
)]
fn gen_bindings() {
    let output = "src/bindings.rs";
    let existing = fs::read_to_string(output).unwrap();

    Bindgen::new()
        .filter("AF_UNSPEC")
        .filter("ERROR_BUFFER_OVERFLOW")
        .filter("ERROR_SUCCESS")
        .filter("GAA_FLAG_INCLUDE_GATEWAYS")
        .filter("GAA_FLAG_INCLUDE_PREFIX")
        .filter("GetAdaptersAddresses")
        .output(output)
        .sys()
        .dead_code()
        .write();

    let out = Command::new("rustfmt")
        .arg("--edition=2018")
        .arg(output)
        .output()
        .unwrap();
    assert!(out.status.success());

    // Check the output is the same as before.
    // Depending on the git configuration the file may have been checked out with `\r\n` newlines or
    // with `\n`. Compare line-by-line to ignore this difference.
    let mut new = fs::read_to_string(output).unwrap();
    if existing.contains("\r\n") && !new.contains("\r\n") {
        new = new.replace("\n", "\r\n");
    } else if !existing.contains("\r\n") && new.contains("\r\n") {
        new = new.replace("\r\n", "\n");
    }

    similar_asserts::assert_eq!(existing, new);
}

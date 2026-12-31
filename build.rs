// Existing no-default-features users had all three transports before protocol selection.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let protocols = [
        ("rtu", cfg!(feature = "rtu")),
        ("ascii", cfg!(feature = "ascii")),
        ("tcpudp", cfg!(feature = "tcpudp")),
    ];
    let legacy = !protocols.iter().any(|&(_, enabled)| enabled);
    for (name, enabled) in protocols {
        println!("cargo:rustc-check-cfg=cfg(proto_{name})");
        if legacy || enabled {
            println!("cargo:rustc-cfg=proto_{name}");
        }
    }
}

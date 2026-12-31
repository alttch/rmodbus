#[cfg(all(proto_tcpudp, proto_rtu, proto_ascii, feature = "std"))]
mod test_std;

#[cfg(not(feature = "std"))]
mod test_nostd;

#[cfg(feature = "std")]
mod test_features;

// Guard the public API independently of the internal protocol cfgs.
#[cfg(not(any(feature = "tcpudp", feature = "rtu", feature = "ascii")))]
#[test]
fn legacy_build_has_all_protocols() {
    use crate::ModbusProto::{Ascii, Rtu, TcpUdp};
    let _ = [Ascii, Rtu, TcpUdp];
}

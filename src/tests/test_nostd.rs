use crate::client::*;
use crate::server::context::ModbusContext;
use crate::server::storage::{ModbusStorageSmall, SMALL_STORAGE_SIZE as STORAGE_SIZE};
use crate::server::*;
use crate::*;
use fixedvec::alloc_stack;
use fixedvec::FixedVec;
use once_cell::sync::Lazy;
use spin::RwLock;

static CTX: Lazy<RwLock<ModbusStorageSmall>> = Lazy::new(<_>::default);

#[test]
fn test_nostd_coil_get_set_bulk() {
    let mut ctx = CTX.write();
    let mut data_mem = alloc_stack!([bool; STORAGE_SIZE]);
    let mut data = FixedVec::new(&mut data_mem);
    let mut result_mem = alloc_stack!([bool; STORAGE_SIZE]);
    let mut result = FixedVec::new(&mut result_mem);
    data.push_all(&[true; 2]).unwrap();
    ctx.set_coils_bulk(5, data.as_slice()).unwrap();
    ctx.get_coils_bulk(5, 2, &mut result).unwrap();
    assert_eq!(result, data);

    data.clear();
    result.clear();

    data.push_all(&[true; 18]).unwrap();
    ctx.set_coils_bulk(25, data.as_slice()).unwrap();
    ctx.get_coils_bulk(25, 18, &mut result).unwrap();
    assert_eq!(result, data);
}

#[test]
fn test_nostd_get_holding_set_bulk() {
    let mut ctx = CTX.write();
    let mut data_mem = alloc_stack!([u16; STORAGE_SIZE]);
    let mut data = FixedVec::new(&mut data_mem);
    let mut result_mem = alloc_stack!([u16; STORAGE_SIZE]);
    let mut result = FixedVec::new(&mut result_mem);

    ctx.clear_holdings();

    data.push_all(&[0x77; 2]).unwrap();
    ctx.set_holdings_bulk(5, data.as_slice()).unwrap();
    ctx.get_holdings_bulk(5, 2, &mut result).unwrap();
    assert_eq!(result, data);

    data.clear();
    result.clear();

    data.push_all(&[0x33; 18]).unwrap();
    ctx.set_holdings_bulk(25, data.as_slice()).unwrap();
    ctx.get_holdings_bulk(25, 18, &mut result).unwrap();
    assert_eq!(result, data);
}

#[test]
fn test_nostd_get_bools_as_u8() {
    let mut ctx = CTX.write();
    let mut data_mem = alloc_stack!([bool; STORAGE_SIZE]);
    let mut data = FixedVec::new(&mut data_mem);
    ctx.clear_coils();
    data.push_all(&[true, true, true, true, true, true, false, false])
        .unwrap();
    ctx.set_coils_bulk(0, data.as_slice()).unwrap();
    let mut result_mem = alloc_stack!([u8; STORAGE_SIZE / 8]);
    let mut result = FixedVec::new(&mut result_mem);
    ctx.get_coils_as_u8(0, 6, &mut result).unwrap();
    assert_eq!(*result.get(0).unwrap(), 0b0011_1111);
    result.clear();
    ctx.get_coils_as_u8(0, 5, &mut result).unwrap();
    assert_eq!(*result.get(0).unwrap(), 0b0001_1111);
    result.clear();
    data.clear();
    data.push_all(&[true, true, false, true, true, true, true, true])
        .unwrap();
    ctx.set_coils_bulk(0, data.as_slice()).unwrap();
    let mut result_mem = alloc_stack!([u8; STORAGE_SIZE / 8]);
    let mut result = FixedVec::new(&mut result_mem);
    ctx.get_coils_as_u8(0, 6, &mut result).unwrap();
    assert_eq!(*result.get(0).unwrap(), 0b0011_1011);
    result.clear();
    ctx.get_coils_as_u8(0, 5, &mut result).unwrap();
    assert_eq!(*result.get(0).unwrap(), 0b0001_1011);
    result.clear();
    data.clear();
    data.push_all(&[
        true, true, false, true, true, true, true, true, // byte 1
        true, true, true, true, false, false, true, false, // byte 2
        false, false, false, true, false, true, // byte 3
    ])
    .unwrap();
    ctx.set_coils_bulk(0, data.as_slice()).unwrap();
    let mut result_mem = alloc_stack!([u8; STORAGE_SIZE / 8]);
    let mut result = FixedVec::new(&mut result_mem);
    ctx.get_coils_as_u8(0, 22, &mut result).unwrap();
    assert_eq!(*result.get(0).unwrap(), 0b1111_1011);
    assert_eq!(*result.get(1).unwrap(), 0b0100_1111);
    assert_eq!(*result.get(2).unwrap(), 0b10_1000);
}

#[test]
fn test_nostd_get_set_regs_as_u8() {
    let mut ctx = CTX.write();
    ctx.clear_holdings();
    let mut data_mem = alloc_stack!([u16; STORAGE_SIZE]);
    let mut data = FixedVec::new(&mut data_mem);
    data.push_all(&[2, 45, 4559, 31, 394, 1, 9, 7, 0, 1, 9])
        .unwrap();
    ctx.set_holdings_bulk(0, data.as_slice()).unwrap();
    let mut result_mem = alloc_stack!([u8; STORAGE_SIZE]);
    let mut result = FixedVec::new(&mut result_mem);
    ctx.get_holdings_as_u8(0, u16::try_from(data.len()).unwrap(), &mut result)
        .unwrap();
    assert_eq!(result[0], 0);
    assert_eq!(result[1], 2);
    for i in 0..10 {
        ctx.set_holding(i, 0).unwrap();
    }
    ctx.set_holdings_from_u8(0, result.as_slice()).unwrap();
    let mut result_mem = alloc_stack!([u16; STORAGE_SIZE]);
    let mut result = FixedVec::new(&mut result_mem);
    ctx.get_holdings_bulk(0, u16::try_from(data.len()).unwrap(), &mut result)
        .unwrap();
    assert_eq!(result, data);
}

#[test]
fn test_nostd_get_set_bools_as_u8() {
    let mut ctx = CTX.write();
    ctx.clear_coils();
    let mut data_mem = alloc_stack!([bool; STORAGE_SIZE]);
    let mut data = FixedVec::new(&mut data_mem);
    data.push_all(&[
        true, true, true, false, true, true, true, true, true, false, false, false, false, false,
    ])
    .unwrap();
    ctx.set_coils_bulk(0, data.as_slice()).unwrap();
    ctx.set_coil(u16::try_from(data.len()).unwrap(), true)
        .unwrap();
    ctx.set_coil(u16::try_from(data.len()).unwrap() + 1, false)
        .unwrap();
    ctx.set_coil(u16::try_from(data.len()).unwrap() + 2, true)
        .unwrap();
    let mut result_mem = alloc_stack!([u8; STORAGE_SIZE]);
    let mut result = FixedVec::new(&mut result_mem);
    ctx.get_coils_as_u8(0, u16::try_from(data.len()).unwrap(), &mut result)
        .unwrap();
    ctx.set_coils_from_u8(0, u16::try_from(data.len()).unwrap(), result.as_slice())
        .unwrap();
    let mut result_mem = alloc_stack!([bool; STORAGE_SIZE]);
    let mut result = FixedVec::new(&mut result_mem);
    ctx.get_coils_bulk(0, u16::try_from(data.len()).unwrap(), &mut result)
        .unwrap();
    assert_eq!(result, data);
    result.clear();
    data.push(true).unwrap();
    data.push(false).unwrap();
    data.push(true).unwrap();
    ctx.get_coils_bulk(0, u16::try_from(data.len()).unwrap(), &mut result)
        .unwrap();
    assert_eq!(result, data);
}

#[cfg(proto_tcpudp)]
fn gen_tcp_frame(data: &[u8]) -> ModbusFrameBuf {
    let mut frame: ModbusFrameBuf = [0; 256];
    frame[0] = 0x77;
    frame[1] = 0x55;
    frame[2] = 0;
    frame[3] = 0;
    let len = u16::try_from(data.len()).unwrap().to_be_bytes();
    frame[4] = len[0];
    frame[5] = len[1];
    for (i, v) in data.iter().enumerate() {
        frame[i + 6] = *v;
    }
    frame
}

#[cfg(proto_tcpudp)]
#[test]
fn test_nostd_frame() {
    let mut ctx = CTX.write();
    ctx.clear_coils();
    ctx.clear_all();
    let mut result_mem = alloc_stack!([u8; 256]);
    let mut result = FixedVec::new(&mut result_mem);
    ctx.set_coil(5, true).unwrap();
    ctx.set_coil(7, true).unwrap();
    ctx.set_coil(9, true).unwrap();
    let request = [1, 1, 0, 5, 0, 5];
    let response = [0x77, 0x55, 0, 0, 0, 4, 1, 1, 1, 0x15];
    let framebuf = gen_tcp_frame(&request);
    let mut frame = ModbusFrame::new(1, &framebuf, ModbusProto::TcpUdp, &mut result);
    frame.parse().unwrap();
    assert!(frame.response_required);
    assert!(frame.processing_required);
    assert_eq!(frame.error, None);
    assert!(frame.readonly);
    frame.process_read(&*ctx).unwrap();
    assert_eq!(frame.error, None);
    frame.finalize_response().unwrap();
    assert_eq!(result.as_slice(), response);
    //check result OOB
    let mut result_mem = alloc_stack!([u8; 10]);
    for i in 0..10 {
        let mut result = FixedVec::new(&mut result_mem[..i]);
        let mut frame = ModbusFrame::new(1, &framebuf, ModbusProto::TcpUdp, &mut result);
        match frame.parse() {
            Ok(()) => {
                if i > 3 {
                    match frame.process_read(&*ctx) {
                        Ok(()) => panic!("{:x?}", result),
                        Err(e) => match e {
                            ErrorKind::OOB => {}
                            _ => panic!("{:?}", e),
                        },
                    }
                } else {
                    panic!("{:x?}", result)
                }
            }
            Err(e) => match e {
                ErrorKind::OOB => {}
                _ => panic!("{:?}", e),
            },
        }
    }
}

#[test]
fn test_nostd_client() {
    let mut ctx = CTX.write();
    ctx.clear_discretes();
    let coils = [
        true, true, true, false, true, true, false, true, true, false, true,
    ];
    let protos = [
        #[cfg(proto_tcpudp)]
        ModbusProto::TcpUdp,
        #[cfg(proto_rtu)]
        ModbusProto::Rtu,
        #[cfg(proto_ascii)]
        ModbusProto::Ascii,
    ];

    for proto in &protos {
        // set coils bulk
        ctx.clear_coils();
        let mut mreq = ModbusRequest::new(2, *proto);
        let mut request_mem = alloc_stack!([u8; 256]);
        let mut request = FixedVec::new(&mut request_mem);
        mreq.generate_set_coils_bulk(100, &coils, &mut request)
            .unwrap();
        let mut response_mem = alloc_stack!([u8; 256]);
        let mut response = FixedVec::new(&mut response_mem);
        let mut framebuf: ModbusFrameBuf = [0; 256];

        match proto {
            #[cfg(proto_ascii)]
            ModbusProto::Ascii => {
                let mut ascii_mem = alloc_stack!([u8; 1024]);
                let mut ascii_frame = FixedVec::new(&mut ascii_mem);
                generate_ascii_frame(request.as_slice(), &mut ascii_frame).unwrap();
                for c in &mut framebuf {
                    *c = 0;
                }
                parse_ascii_frame(ascii_frame.as_slice(), ascii_frame.len(), &mut framebuf, 0)
                    .unwrap();
            }
            #[cfg(any(proto_tcpudp, proto_rtu))]
            _ => {
                for i in 0..request.len() {
                    framebuf[i] = request[i];
                }
            }
        }

        let mut frame = ModbusFrame::new(2, &framebuf, *proto, &mut response);
        frame.parse().unwrap();
        assert!(frame.response_required);
        assert!(frame.processing_required);
        assert_eq!(frame.error, None);
        assert!(!frame.readonly);
        frame.process_write(&mut *ctx).unwrap();
        assert_eq!(frame.error, None);
        frame.finalize_response().unwrap();
        mreq.parse_ok(response.as_slice()).unwrap();
        for i in 100..100 + coils.len() {
            assert_eq!(
                ctx.get_coil(u16::try_from(i).unwrap()).unwrap(),
                coils[i - 100]
            );
        }

        // reading coils
        let mut mreq = ModbusRequest::new(3, *proto);
        let mut request_mem = alloc_stack!([u8; 256]);
        let mut request = FixedVec::new(&mut request_mem);
        mreq.generate_get_coils(100, u16::try_from(coils.len()).unwrap(), &mut request)
            .unwrap();
        let mut response_mem = alloc_stack!([u8; 256]);
        let mut response = FixedVec::new(&mut response_mem);
        let mut framebuf: ModbusFrameBuf = [0; 256];

        match proto {
            #[cfg(proto_ascii)]
            ModbusProto::Ascii => {
                let mut ascii_mem = alloc_stack!([u8; 1024]);
                let mut ascii_frame = FixedVec::new(&mut ascii_mem);
                generate_ascii_frame(request.as_slice(), &mut ascii_frame).unwrap();
                for c in &mut framebuf {
                    *c = 0;
                }
                parse_ascii_frame(ascii_frame.as_slice(), ascii_frame.len(), &mut framebuf, 0)
                    .unwrap();
            }
            #[cfg(any(proto_tcpudp, proto_rtu))]
            _ => {
                for i in 0..request.len() {
                    framebuf[i] = request[i];
                }
            }
        }
        let mut frame = ModbusFrame::new(3, &framebuf, *proto, &mut response);
        frame.parse().unwrap();
        assert!(frame.response_required);
        assert!(frame.processing_required);
        assert_eq!(frame.error, None);
        assert!(frame.readonly);
        frame.process_read(&*ctx).unwrap();
        assert_eq!(frame.error, None);
        frame.finalize_response().unwrap();
        let mut result_mem = alloc_stack!([bool; 256]);
        let mut result = FixedVec::new(&mut result_mem);
        mreq.parse_bool(response.as_slice(), &mut result).unwrap();
        assert_eq!(result.as_slice(), coils);
    }
}

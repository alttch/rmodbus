## Changelog

### v0.14.0

* Select transports with `rtu`, `ascii` and `tcpudp` (#57). Defaults include
  all three and `std`. With defaults disabled, selecting no transport keeps
  all three available for existing `no_std` users.
* Reject read responses whose byte count differs from the payload length (#60).
* Avoid underflow when parsing short register responses (#61).
* Correct gateway exceptions: path unavailable is `0x0A`, target failed
  to respond is `0x0B` (#63).
* Pin the development toolchain to Rust 1.95.0.

### v0.13.0

* Server broadcast units now default to `[0]` instead of `[0, 255]`. Unit 255
  is answered normally when configured as the server's unit ID.
* Add `ModbusFrame::with_broadcast_units(&[...])` to replace the broadcast list
  without allocation. Use `&[0, 255]` for the legacy behavior, or `&[]` to disable
  broadcast handling. Other unit-ID matching rules are unchanged.

### v0.12.2

* Fix `guess_response_frame_len` docs and per-protocol minimum-buffer requirements; RTU exception responses (5 bytes on
  the wire) are now correctly described.

* `guess_response_frame_len` and `guess_request_frame_len` return `ErrorKind::OOB` on buffers shorter than the
  per-protocol minimum instead of panicking.

* Added `examples/rtuclient.rs` demonstrating the correct read pattern for RTU exception responses.

### v0.12

* Bump Rust version to 1.86
* Bump `heapless` to 0.9.1

### v0.11

* Replace error code and function code consts with enums

### v0.10

* `ModbusContext` has been extended with methods to set/get boolean registers
  with `u8`-slices

### v0.9

* Added [defmt](https://crates.io/crates/defmt) support (via a feature)

* ModbusContext has become a trait

* Bug fixes and code refactoring

### v0.8.0

* Events system (experimental)

* ModbusFrameBuf is no longer mandatory. The crate functions accept frames of
  any length (u8-slices).

### v0.7.0

* ModbusContext has become a struct with custom context sizes with generic
  constants
* Use ModbusContextSmall for small contexts and ModbusContextFull for big ones
* Removed built-in dump/restore methods (use serde, bincode or custom ones)

### v0.6.3

* Moved modbus constants into a `consts` module.
* Reworked the crate dependency and cargo-feature structure. Features are now
  additive only. Instead of the `nostd` feature, a `std` one can be opted-out
  by specifying `default-features = false`. Similarly, instead of the
  `smallcontext` feature, there is now a `fullcontext` feature which is also
  enabled by default.
* Crate structure cleanup.

### v0.6

* `guess_request_frame_len` function now supports TCP (and perhaps UDP)
* huge code refactoring, fixed and formatted for the nowadays Rust standards
* majority of functions correctly check overflows and report errors instead of
  invalid values/panics

### v0.5

* Common functions and structures moved to main crate module
* Modbus client

### v0.4

* Modbus context is no longer created automatically and no mutex guard is
  provided by default. Use ModbusContext::new() to create context object and
  then use it as you wish - protect with any kind of Mutex, with RwLock or just
  put into UnsafeCell.
* Context SDK changes: all functions moved inside context, removed unnecessary
  ones, function args optimized.
* FixedVec support included by default, both in std and nostd.
* Added support for 64-bit integers

VERSION := `grep ^version Cargo.toml|cut -d\" -f2`

all: test

test: test-std test-nostd

fuzz:
  cd fuzz && cargo run --release

test-std:
	cargo test --all-features -- --test-threads=1 --nocapture

test-nostd:
	cargo test tests --no-default-features -- --test-threads=1 --nocapture

tag:
	git tag -a v{{VERSION}} -m v{{VERSION}}
	git push origin --tags

doc:
	cargo doc

pub: doc test publish-cargo-crate tag

publish-cargo-crate:
	cargo publish

# Test every protocol subset, including legacy builds with no transport flags.
test-protocols:
    #!/bin/sh
    set -eu
    for profile in std heapless,fixedvec; do
        for protocols in "" rtu ascii tcpudp rtu,ascii rtu,tcpudp ascii,tcpudp rtu,ascii,tcpudp; do
            cargo test --no-default-features --features "$profile${protocols:+,$protocols}" -- --test-threads=1
        done
    done

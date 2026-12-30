build:
        cargo auditable build

build-release:
        cargo auditable build --release

clean:
        cargo clean

run *ARGS:
        cargo run {{ARGS}}

format:
        cargo fmt

format-check:
        cargo fmt --check

docs:
        cargo doc --no-deps
        ouch compress ./target/doc/ docs.zip

lint:
        cargo clippy

test:
        cargo test

reproducible-build:
        echo "[*] Compiling release build #1 ..."
        just build-release
        cksum --algorithm sha2 --length 256 ./target/release/xorcist_bin > /tmp/xorcist_bin.sha256sum
        just clean
        echo "[*] Compiling release build #2 ..."
        just build-release
        cksum --algorithm sha2 --length 256 --check /tmp/xorcist_bin.sha256sum

audit: build
        cargo audit bin ./target/debug/xorcist_bin

audit-release: build-release
        cargo audit bin ./target/release/xorcist_bin

broken-links:
        lychee --root-dir . --exclude-path target/ --offline .

sbom:
        cargo cyclonedx --format json

semver-checks:
        cargo semver-checks --baseline-rev $(git rev-parse HEAD~1)

install-hooks:
        prek install

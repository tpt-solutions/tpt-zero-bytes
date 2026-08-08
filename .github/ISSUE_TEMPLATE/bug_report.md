name: Bug report
description: Report a correctness, build, or API issue in a tpt-zero-bytes crate
labels: [bug]
body:
  - type: dropdown
    id: crate
    attributes:
      label: Affected crate
      description: Which crate is the issue in?
      options:
        - tpt-zero-bloom
        - tpt-zero-bitset
        - tpt-zero-mem
        - tpt-zero-base85
        - tpt-zero-cidr
        - tpt-zero-checkdigit
        - out-zero-base64
        - out-zero-hex
        - out-zero-endian
        - out-zero-varint
        - out-zero-bytes
        - out-zero-compact
        - out-zero-crc
        - out-zero-checksum
        - out-zero-fnv
        - out-zero-siphash
        - out-zero-murmur
        - out-zero-xxhash
        - out-zero-cobs
        - out-zero-bitfield
        - out-zero-uuid
        - out-zero-mac
        - out-zero-ip
        - other / workspace-wide
    validations:
      required: true
  - type: textarea
    id: what
    attributes:
      label: What happened?
      description: A clear description of the bug and what you expected instead.
    validations:
      required: true
  - type: textarea
    id: repro
    attributes:
      label: Reproduction
      description: Minimal code sample or input bytes that trigger the issue.
      render: rust
    validations:
      required: true
  - type: input
    id: target
    attributes:
      label: Target / toolchain
      description: e.g. x86_64-unknown-linux-gnu (stable), thumbv6m-none-eabi, wasm32-unknown-unknown
    validations:
      required: false

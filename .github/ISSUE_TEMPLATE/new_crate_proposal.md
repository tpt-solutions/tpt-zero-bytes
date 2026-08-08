name: New crate proposal
description: Propose a new tpt-zero-bytes crate (encoding, integrity, bit-level, or identifier/network)
labels: [proposal]
body:
  - type: input
    id: name
    attributes:
      label: Proposed crate name
      description: Must follow the prefix rule — `tpt-zero-*` if it has a real no_std/no-alloc/zero-dep differentiator, `out-zero-*` otherwise.
    validations:
      required: true
  - type: dropdown
    id: publish
    attributes:
      label: Publish to crates.io?
      options:
        - "Yes (tpt-zero-*)"
        - "No, internal only (out-zero-*)"
    validations:
      required: true
  - type: textarea
    id: purpose
    attributes:
      label: Purpose & differentiator
      description: What does it do, and why does it belong in this workspace? For published crates, name the incumbent it replaces and why this is better for no_std/no-alloc.
    validations:
      required: true
  - type: textarea
    id: scope
    attributes:
      label: Scope & API sketch
      description: Brief description of the public API and any reference vectors used for correctness.
    validations:
      required: false
  - type: checkboxes
    id: constraints
    attributes:
      label: Constraints
      options:
        - label: "#![no_std] and no heap allocation"
        - label: Zero external production dependencies
        - label: No dependency on other crates in this workspace

name: Pull request
description: Describe your changes for review
labels: [review]
body:
  - type: textarea
    id: summary
    attributes:
      label: Summary
      description: What does this PR change and why?
    validations:
      required: true
  - type: checkboxes
    id: checks
    attributes:
      label: Checklist
      options:
        - label: "cargo fmt --all -- --check passes"
        - label: "cargo clippy --workspace --all-targets -- -D warnings passes"
        - label: "cargo test --workspace passes (incl. doctests)"
        - label: "Cross-compiles to thumbv6m-none-eabi and wasm32-unknown-unknown"
        - label: "Documentation leads with the differentiator (for published crates)"
    validations:
      required: true

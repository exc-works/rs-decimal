# Changelog

## 0.1.0-alpha.1 — 2026-12-10

- Store small coefficients as inline signed magnitudes and use native `u128`
  arithmetic for parsing, arithmetic, rounding and binary conversion. Larger
  coefficients use arbitrary precision. The first `coefficient()` borrow of
  a nonzero inline value materializes a cached `BigInt`.

- Avoid enormous powers of ten when rounding tiny values, multiplying at reduced
  precision, dividing by a sufficiently scaled denominator, or computing zero
  quotient/remainder. Preserve rounding, scale, initialization and error rules.
  Reject exhausted certification budgets before allocating the output multiplier;
  skip scale expansion for zero parsing, constructors and rational conversion.
  Document distinct wire/algorithm
  limits without adding a context API or narrowing supported numeric ranges.

- Breaking alpha API change: ordinary fallible constructors, arithmetic, precision
  changes, Log2, raw rounding-mode conversion, most-significant-bit validation and
  Go formatting return `Result` for expected failures. Negative precision also
  returns `Err` from APIs that already returned `Result`. Only explicit `must_*`
  methods retain input-related panics. Numerical/state/protocol behavior and
  existing resource limits are unchanged; see the Rust API migration guide.
- Update callers, error/state regressions and the differential comparator to
  verify the intentional Go-panic/Rust-error mapping without accepting Rust panics.

- Align with exc-works/decimal v0.10.0 at
  `c828ca07332c3c70d1ea5713c6c3a00288a51acd` (166 mapped API declarations).
  `decimal_between` now accepts an uninitialized Decimal if the inclusive range
  contains zero. Use `decimal_required` to check that a field was initialized.
  Differential tests cover both sides of Go's 128-bit coefficient boundary.
- Decode YAML literal and folded blocks and quoted floats as exact decimals.
- Preserve decimal scale, uninitialized zero, seven rounding modes and exact
  integer/rational conversions; certify root/logarithm/exponential rounding.
- Support text, Go binary and driver-neutral SQL conversion, with optional
  JSON, Serde, YAML, XML, BSON, SQLx PostgreSQL, validation and configuration.
- Supply fixed cross-language fixtures, an independent rational/interval oracle,
  32/64-bit paired checks, platform CI and real PostgreSQL round-trip tests.
- Capture actual operand state after differential operations, including failures.
- Document precision, null, error and panic contracts with executable examples.

This is an alpha API. Rust-specific mappings and intentional compatibility
boundaries are recorded in `docs/api-compatibility.md`.

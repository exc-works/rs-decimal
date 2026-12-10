---
locale: en-GB
source_revision: a5264fb4d8caf924f565682155c11bc55a6e22abcc8c08433364b921ebabb3e8
translation_provenance: en-US-reviewed-reuse
api_id: COMPATIBILITY_REVISION
---
# COMPATIBILITY_REVISION

Inspect the upstream Go revision used for compatibility checks.

```rust
const COMPATIBILITY_REVISION: & str = "c828ca07332c3c70d1ea5713c6c3a00288a51acd"
```

## Normal usage and semantics

This immutable &str is a source revision, not the current Rust/web build commit. The browser reads the same constant from compiled Rust. Do not interpret it as a package version or deployment identifier.

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="type-compatibility-revision" locale="en-GB" />

The shared example runs in native Rust and the browser.

## Related documentation

[Decimal](./decimal) · [NullDecimal](./nulldecimal) · [new_from_string](./decimal-new-from-string)

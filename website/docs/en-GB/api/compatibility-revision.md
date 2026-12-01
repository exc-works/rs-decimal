---
locale: en-GB
source_revision: fe06a21ba8369072f900e54d22adab97d44cb526b0a3e43572c1b7e794172928
translation_provenance: en-US-reviewed-reuse
api_id: COMPATIBILITY_REVISION
---
# COMPATIBILITY_REVISION

Inspect the upstream Go revision used for compatibility checks.

```rust
const COMPATIBILITY_REVISION: & str = "157f215733e5bd1acf71272fcdae6d99883d3ee4"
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

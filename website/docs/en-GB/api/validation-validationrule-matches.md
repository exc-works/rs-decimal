---
locale: en-GB
source_revision: 657ed669ab7ba4badb4f54cdb7c14609045a88f934ea121b562bef7116748f6a
translation_provenance: en-US-reviewed-reuse
api_id: "validation::ValidationRule::matches"
---
# validation::ValidationRule::matches

Evaluate an exact decimal rule.

```rust
fn matches (& self , value : & Decimal) -> bool
```

## Parameters, return and normal usage

value: &Decimal/Decimal; returns bool/boolean and preserves both the rule and value. Rules compare exact Decimal values without a floating-point conversion. decimal_required checks initialization, so initialized zero passes. Numeric rules evaluate an uninitialised Decimal as zero at scale 0. between includes both endpoints of lower~upper. Zero fails the positive, negative and nonzero rules. max_precision checks stored scale, including retained trailing zeros; it does not imply required.

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="validation-validation-validationrule-matches" locale="en-GB" />

## Related methods

[parse](./validation-validationrule-parse) · [validate_decimal](./validation-validate-decimal) · [translate](./validation-validationmessages-translate)

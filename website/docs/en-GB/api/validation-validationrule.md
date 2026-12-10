---
locale: en-GB
source_revision: e0ebce56300296b6ce57ab849d5c8e68ca33789ea299ad6643e57ed28e4408b4
translation_provenance: en-US-reviewed-reuse
api_id: "validation::ValidationRule"
---
# validation::ValidationRule

Evaluate an exact decimal rule.

```rust
pub struct ValidationRule
```

## Parameters, return and normal usage

Create a rule with parse(tag, parameter), then reuse it for matches or validate. Rule parameters are checked once at construction; browser handles belong to one run and may be freed explicitly. Rules compare exact Decimal values without a floating-point conversion. decimal_required checks initialization, so initialized zero passes. Numeric rules evaluate an uninitialised Decimal as zero at scale 0. between includes both endpoints of lower~upper. Zero fails the positive, negative and nonzero rules. max_precision checks stored scale, including retained trailing zeros; it does not imply required.

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="validation-validation-validationrule" locale="en-GB" />

## Related methods

[parse](./validation-validationrule-parse) · [validate_decimal](./validation-validate-decimal) · [translate](./validation-validationmessages-translate)

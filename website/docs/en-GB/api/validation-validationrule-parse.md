---
locale: en-GB
source_revision: 14ffb41faf581bcdb2e0fece716dabf78605f91a2833bdc130daa362a6eaa530
translation_provenance: en-US-reviewed-reuse
api_id: "validation::ValidationRule::parse"
---
# validation::ValidationRule::parse

Evaluate an exact decimal rule.

```rust
fn parse (tag : & str , parameter : & str) -> Result < Self , DecimalError >
```

## Parameters, return and normal usage

tag: &str/string, parameter: &str/string; returns `Result<ValidationRule, DecimalError>`/a rule handle. Use full tags such as decimal_gt. Comparison parameters are decimal text; between takes lower~upper; max_precision takes a nonnegative isize. Unknown tags, malformed parameters and reversed ranges return InvalidArgument. On wasm32, isize is signed 32-bit. Parameter-free rules retain but do not interpret parameter text. Rules compare exact Decimal values without a floating-point conversion. decimal_required checks initialization, so initialized zero passes. Numeric rules evaluate an uninitialised Decimal as zero at scale 0. between includes both endpoints of lower~upper. Zero fails the positive, negative and nonzero rules. max_precision checks stored scale, including retained trailing zeros; it does not imply required.

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="validation-validation-validationrule-parse" locale="en-GB" />

## Related methods

[parse](./validation-validationrule-parse) · [validate_decimal](./validation-validate-decimal) · [translate](./validation-validationmessages-translate)

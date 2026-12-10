---
locale: zh-Hans
source_revision: 657ed669ab7ba4badb4f54cdb7c14609045a88f934ea121b562bef7116748f6a
api_id: "validation::ValidationRule::matches"
---
# validation::ValidationRule::matches

执行精确的小数规则。

```rust
fn matches (& self , value : & Decimal) -> bool
```

## 参数、返回值及常规用法

value: &Decimal/Decimal；返回 bool/boolean，并保留规则与数值。规则精确比较 Decimal，不经过浮点转换。decimal_required 检查初始化，因此已初始化零通过。数值规则将未初始化的 Decimal 视为 scale 为 0 的零。between 包含 lower~upper 的两个端点。零无法通过 positive、negative 或 nonzero 校验。max_precision 检查存储的 scale，包括保留的末尾零；它不隐含 required。

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="validation-validation-validationrule-matches" locale="zh-Hans" />

## 相关方法

[parse](./validation-validationrule-parse) · [validate_decimal](./validation-validate-decimal) · [translate](./validation-validationmessages-translate)

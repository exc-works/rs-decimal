---
locale: zh-Hans
source_revision: e0ebce56300296b6ce57ab849d5c8e68ca33789ea299ad6643e57ed28e4408b4
api_id: "validation::ValidationRule"
---
# validation::ValidationRule

执行精确的小数规则。

```rust
pub struct ValidationRule
```

## 参数、返回值及常规用法

通过 parse(tag, parameter) 创建规则，再复用于 matches 或 validate。构造时检查参数，浏览器句柄属于本次运行，可以显式释放。规则精确比较 Decimal，不经过浮点转换。decimal_required 检查初始化，因此已初始化零通过。数值规则将未初始化的 Decimal 视为 scale 为 0 的零。between 包含 lower~upper 的两个端点。零无法通过 positive、negative 或 nonzero 校验。max_precision 检查存储的 scale，包括保留的末尾零；它不隐含 required。

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="validation-validation-validationrule" locale="zh-Hans" />

## 相关方法

[parse](./validation-validationrule-parse) · [validate_decimal](./validation-validate-decimal) · [translate](./validation-validationmessages-translate)

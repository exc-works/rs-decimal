---
locale: zh-Hans
source_revision: 14ffb41faf581bcdb2e0fece716dabf78605f91a2833bdc130daa362a6eaa530
api_id: "validation::ValidationRule::parse"
---
# validation::ValidationRule::parse

执行精确的小数规则。

```rust
fn parse (tag : & str , parameter : & str) -> Result < Self , DecimalError >
```

## 参数、返回值及常规用法

tag: &str/string，parameter: &str/string；返回 `Result<ValidationRule, DecimalError>`/规则句柄。使用 decimal_gt 等完整标签。比较参数为小数文本，between 使用 lower~upper，max_precision 使用非负 isize。未知标签、错误参数和反向区间返回 InvalidArgument。在 wasm32 上 isize 为有符号 32 位。不需要参数的规则保留但不解释参数文本。规则精确比较 Decimal，不经过浮点转换。decimal_required 检查初始化，因此已初始化零通过。数值规则将未初始化的 Decimal 视为 scale 为 0 的零。between 包含 lower~upper 的两个端点。零无法通过 positive、negative 或 nonzero 校验。max_precision 检查存储的 scale，包括保留的末尾零；它不隐含 required。

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="validation-validation-validationrule-parse" locale="zh-Hans" />

## 相关方法

[parse](./validation-validationrule-parse) · [validate_decimal](./validation-validate-decimal) · [translate](./validation-validationmessages-translate)

---
locale: zh-Hant
source_revision: 657ed669ab7ba4badb4f54cdb7c14609045a88f934ea121b562bef7116748f6a
translation_provenance: zh-Hans-terminology-reviewed
api_id: "validation::ValidationRule::matches"
---
# validation::ValidationRule::matches

執行精確的小數規則。

```rust
fn matches (& self , value : & Decimal) -> bool
```

## 參數、回傳值及常規用法

value: &Decimal/Decimal；回傳 bool/boolean，並保留規則與數值。規則精確比較 Decimal，不經過浮點轉換。decimal_required 檢查初始化，因此已初始化零透過。數值規則將未初始化的 Decimal 視為 scale 為 0 的零。between 包含 lower~upper 的兩個端點。零無法通過 positive、negative 或 nonzero 驗證。max_precision 檢查儲存的 scale，包括保留的末尾零；它不隱含 required。

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="validation-validation-validationrule-matches" locale="zh-Hant" />

## 相關方法

[parse](./validation-validationrule-parse) · [validate_decimal](./validation-validate-decimal) · [translate](./validation-validationmessages-translate)

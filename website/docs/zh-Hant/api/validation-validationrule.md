---
locale: zh-Hant
source_revision: e0ebce56300296b6ce57ab849d5c8e68ca33789ea299ad6643e57ed28e4408b4
translation_provenance: zh-Hans-terminology-reviewed
api_id: "validation::ValidationRule"
---
# validation::ValidationRule

執行精確的小數規則。

```rust
pub struct ValidationRule
```

## 參數、回傳值及常規用法

透過 parse(tag, parameter) 建立規則，再重複使用於 matches 或 validate。建構時檢查參數，瀏覽器控制代碼屬於本次執行，可以顯式釋放。規則精確比較 Decimal，不經過浮點轉換。decimal_required 檢查初始化，因此已初始化零透過。數值規則將未初始化的 Decimal 視為 scale 為 0 的零。between 包含 lower~upper 的兩個端點。零無法通過 positive、negative 或 nonzero 驗證。max_precision 檢查儲存的 scale，包括保留的末尾零；它不隱含 required。

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="validation-validation-validationrule" locale="zh-Hant" />

## 相關方法

[parse](./validation-validationrule-parse) · [validate_decimal](./validation-validate-decimal) · [translate](./validation-validationmessages-translate)

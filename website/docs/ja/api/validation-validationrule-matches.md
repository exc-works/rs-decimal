---
locale: ja
source_revision: 657ed669ab7ba4badb4f54cdb7c14609045a88f934ea121b562bef7116748f6a
translation_provenance: en-US-japanese-reviewed
api_id: "validation::ValidationRule::matches"
---
# validation::ValidationRule::matches

正確な小数の規則を評価します。

```rust
fn matches (& self , value : & Decimal) -> bool
```

## 引数、戻り値、通常の使い方

value: &Decimal/Decimal。bool/boolean を返し、規則と値の両方を保持します。規則は浮動小数点変換なしに正確な Decimal 値を比較します。decimal_required は初期化状態を調べるため、初期化済みのゼロは通過します。数値ルールは未初期化の Decimal をスケール 0 のゼロとして扱います。between の lower~upper は両端を含みます。ゼロは positive、negative、nonzero の各ルールを満たしません。max_precision は末尾のゼロを含む保存スケールを調べ、required は暗黙に要求しません。

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="validation-validation-validationrule-matches" locale="ja" />

## 関連メソッド

[parse](./validation-validationrule-parse) · [validate_decimal](./validation-validate-decimal) · [translate](./validation-validationmessages-translate)

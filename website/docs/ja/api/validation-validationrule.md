---
locale: ja
source_revision: e0ebce56300296b6ce57ab849d5c8e68ca33789ea299ad6643e57ed28e4408b4
translation_provenance: en-US-japanese-reviewed
api_id: "validation::ValidationRule"
---
# validation::ValidationRule

正確な小数の規則を評価します。

```rust
pub struct ValidationRule
```

## 引数、戻り値、通常の使い方

parse(tag, parameter) で規則を作成し、matches や validate で再利用します。引数は構築時に 1 回検証します。ブラウザーのハンドルは 1 回の実行に属し、明示的に解放できます。規則は浮動小数点変換なしに正確な Decimal 値を比較します。decimal_required は初期化状態を調べるため、初期化済みのゼロは通過します。数値ルールは未初期化の Decimal をスケール 0 のゼロとして扱います。between の lower~upper は両端を含みます。ゼロは positive、negative、nonzero の各ルールを満たしません。max_precision は末尾のゼロを含む保存スケールを調べ、required は暗黙に要求しません。

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="validation-validation-validationrule" locale="ja" />

## 関連メソッド

[parse](./validation-validationrule-parse) · [validate_decimal](./validation-validate-decimal) · [translate](./validation-validationmessages-translate)

---
locale: ja
source_revision: fe06a21ba8369072f900e54d22adab97d44cb526b0a3e43572c1b7e794172928
translation_provenance: en-US-japanese-reviewed
api_id: COMPATIBILITY_REVISION
---
# COMPATIBILITY_REVISION

互換性検証に使う上流 Go のリビジョンを確認します。

```rust
const COMPATIBILITY_REVISION: & str = "157f215733e5bd1acf71272fcdae6d99883d3ee4"
```

## 通常の使い方と意味

この不変の &str はソースリビジョンであり、現在の Rust/web ビルドのコミットではありません。ブラウザーはコンパイルされた Rust から同じ定数を読み取ります。パッケージのバージョンやデプロイ識別子として解釈しないでください。

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="type-compatibility-revision" locale="ja" />

共通の例をネイティブ Rust とブラウザーで実行します。

## 関連ドキュメント

[Decimal](./decimal) · [NullDecimal](./nulldecimal) · [new_from_string](./decimal-new-from-string)

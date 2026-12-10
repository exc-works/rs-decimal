---
locale: ja
source_revision: a5264fb4d8caf924f565682155c11bc55a6e22abcc8c08433364b921ebabb3e8
translation_provenance: en-US-japanese-reviewed
api_id: COMPATIBILITY_REVISION
---
# COMPATIBILITY_REVISION

互換性検証に使う上流 Go のリビジョンを確認します。

```rust
const COMPATIBILITY_REVISION: & str = "c828ca07332c3c70d1ea5713c6c3a00288a51acd"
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

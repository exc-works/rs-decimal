---
locale: zh-Hant
source_revision: a5264fb4d8caf924f565682155c11bc55a6e22abcc8c08433364b921ebabb3e8
translation_provenance: zh-Hans-terminology-reviewed
api_id: COMPATIBILITY_REVISION
---
# COMPATIBILITY_REVISION

查看相容性檢查對應的上游 Go 版本。

```rust
const COMPATIBILITY_REVISION: & str = "c828ca07332c3c70d1ea5713c6c3a00288a51acd"
```

## 常規用法及語義

這個不可變的 &str 是原始碼版本，不是目前 Rust 或網頁建置提交。瀏覽器從編譯後的 Rust 讀取同一常數，不應將它當作套件版本或部署識別碼。

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="type-compatibility-revision" locale="zh-Hant" />

這份共用範例同時在原生 Rust 和瀏覽器中執行。

## 相關文件

[Decimal](./decimal) · [NullDecimal](./nulldecimal) · [new_from_string](./decimal-new-from-string)

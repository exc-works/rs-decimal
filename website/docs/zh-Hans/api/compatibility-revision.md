---
locale: zh-Hans
source_revision: a5264fb4d8caf924f565682155c11bc55a6e22abcc8c08433364b921ebabb3e8
api_id: COMPATIBILITY_REVISION
---
# COMPATIBILITY_REVISION

查看兼容性检查对应的上游 Go 版本。

```rust
const COMPATIBILITY_REVISION: & str = "c828ca07332c3c70d1ea5713c6c3a00288a51acd"
```

## 常规用法及语义

这个不可变的 &str 是源码版本，不是当前 Rust 或网页构建提交。浏览器从编译后的 Rust 读取同一常量，不应将它当作包版本或部署标识。

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="type-compatibility-revision" locale="zh-Hans" />

这份共用示例同时在原生 Rust 和浏览器中执行。

## 相关文档

[Decimal](./decimal) · [NullDecimal](./nulldecimal) · [new_from_string](./decimal-new-from-string)

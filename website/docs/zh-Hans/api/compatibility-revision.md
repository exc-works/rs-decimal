---
locale: zh-Hans
source_revision: fe06a21ba8369072f900e54d22adab97d44cb526b0a3e43572c1b7e794172928
api_id: COMPATIBILITY_REVISION
---
# COMPATIBILITY_REVISION

查看兼容性检查对应的上游 Go 版本。

```rust
const COMPATIBILITY_REVISION: & str = "157f215733e5bd1acf71272fcdae6d99883d3ee4"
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

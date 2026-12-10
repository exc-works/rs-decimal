---
locale: ko
source_revision: a5264fb4d8caf924f565682155c11bc55a6e22abcc8c08433364b921ebabb3e8
translation_provenance: en-US-korean-reviewed
api_id: COMPATIBILITY_REVISION
---
# COMPATIBILITY_REVISION

호환성 검사에 사용하는 업스트림 Go 리비전을 확인합니다.

```rust
const COMPATIBILITY_REVISION: & str = "c828ca07332c3c70d1ea5713c6c3a00288a51acd"
```

## 일반적인 사용법과 의미

이 불변 &str은 소스 리비전이며 현재 Rust/web 빌드 커밋이 아닙니다. 브라우저는 컴파일된 Rust에서 같은 상수를 읽습니다. 패키지 버전이나 배포 식별자로 해석하지 마세요.

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="type-compatibility-revision" locale="ko" />

공유 예제는 네이티브 Rust와 브라우저에서 실행됩니다.

## 관련 문서

[Decimal](./decimal) · [NullDecimal](./nulldecimal) · [new_from_string](./decimal-new-from-string)

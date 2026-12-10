---
locale: ko
source_revision: 657ed669ab7ba4badb4f54cdb7c14609045a88f934ea121b562bef7116748f6a
translation_provenance: en-US-korean-reviewed
api_id: "validation::ValidationRule::matches"
---
# validation::ValidationRule::matches

정확한 소수 규칙을 평가합니다.

```rust
fn matches (& self , value : & Decimal) -> bool
```

## 매개변수, 반환값, 일반적인 사용법

value: &Decimal/Decimal. bool/boolean을 반환하고 규칙과 값을 모두 유지합니다. 규칙은 부동소수점 변환 없이 정확한 Decimal 값을 비교합니다. decimal_required는 초기화를 검사하므로 초기화된 0은 통과합니다. 수치 규칙은 초기화되지 않은 Decimal을 소수 자릿수가 0인 숫자 0으로 처리합니다. between은 lower~upper의 양 끝을 포함합니다. 0은 positive, negative, nonzero 규칙을 통과하지 못합니다. max_precision은 유지된 후행 0을 포함한 저장 소수 자릿수를 검사하며 required를 암묵적으로 요구하지 않습니다.

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="validation-validation-validationrule-matches" locale="ko" />

## 관련 메서드

[parse](./validation-validationrule-parse) · [validate_decimal](./validation-validate-decimal) · [translate](./validation-validationmessages-translate)

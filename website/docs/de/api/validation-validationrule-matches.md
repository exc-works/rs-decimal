---
locale: de
source_revision: 657ed669ab7ba4badb4f54cdb7c14609045a88f934ea121b562bef7116748f6a
translation_provenance: en-US-german-reviewed
api_id: "validation::ValidationRule::matches"
---
# validation::ValidationRule::matches

Eine exakte Dezimalregel auswerten.

```rust
fn matches (& self , value : & Decimal) -> bool
```

## Parameter, Rückgabe und übliche Verwendung

value: &Decimal/Decimal; liefert bool/boolean und erhält Regel und Wert. Regeln vergleichen exakte Decimal-Werte ohne Gleitkommakonvertierung. decimal_required prüft Initialisierung; initialisierte Null besteht daher. Numerische Regeln behandeln einen nicht initialisierten Decimal-Wert als Null mit Skala 0. between schließt beide Grenzen von lower~upper ein. Null erfüllt die Regeln positive, negative und nonzero nicht. max_precision prüft gespeicherte Skala einschließlich erhaltener nachgestellter Nullen; required ist dadurch nicht impliziert.

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="validation-validation-validationrule-matches" locale="de" />

## Verwandte Methoden

[parse](./validation-validationrule-parse) · [validate_decimal](./validation-validate-decimal) · [translate](./validation-validationmessages-translate)

---
locale: de
source_revision: e0ebce56300296b6ce57ab849d5c8e68ca33789ea299ad6643e57ed28e4408b4
translation_provenance: en-US-german-reviewed
api_id: "validation::ValidationRule"
---
# validation::ValidationRule

Eine exakte Dezimalregel auswerten.

```rust
pub struct ValidationRule
```

## Parameter, Rückgabe und übliche Verwendung

Mit parse(tag, parameter) eine Regel erzeugen und für matches oder validate wiederverwenden. Regelparameter werden einmal bei Konstruktion geprüft; Browserhandles gehören zu einem Lauf und können explizit freigegeben werden. Regeln vergleichen exakte Decimal-Werte ohne Gleitkommakonvertierung. decimal_required prüft Initialisierung; initialisierte Null besteht daher. Numerische Regeln behandeln einen nicht initialisierten Decimal-Wert als Null mit Skala 0. between schließt beide Grenzen von lower~upper ein. Null erfüllt die Regeln positive, negative und nonzero nicht. max_precision prüft gespeicherte Skala einschließlich erhaltener nachgestellter Nullen; required ist dadurch nicht impliziert.

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="validation-validation-validationrule" locale="de" />

## Verwandte Methoden

[parse](./validation-validationrule-parse) · [validate_decimal](./validation-validate-decimal) · [translate](./validation-validationmessages-translate)

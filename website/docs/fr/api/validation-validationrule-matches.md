---
locale: fr
source_revision: 657ed669ab7ba4badb4f54cdb7c14609045a88f934ea121b562bef7116748f6a
translation_provenance: en-US-french-reviewed
api_id: "validation::ValidationRule::matches"
---
# validation::ValidationRule::matches

Évaluer une règle décimale exacte.

```rust
fn matches (& self , value : & Decimal) -> bool
```

## Paramètres, résultat et utilisation courante

value : &Decimal/Decimal ; renvoie bool/boolean et préserve la règle comme la valeur. Les règles comparent exactement les valeurs Decimal sans conversion flottante. decimal_required vérifie l’initialisation : un zéro initialisé passe donc le test. Les règles numériques traitent un Decimal non initialisé comme un zéro à l’échelle 0. between inclut les deux bornes de lower~upper. Zéro échoue aux règles positive, negative et nonzero. max_precision vérifie l’échelle stockée, y compris les zéros finaux conservés ; cela n’implique pas required.

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="validation-validation-validationrule-matches" locale="fr" />

## Méthodes associées

[parse](./validation-validationrule-parse) · [validate_decimal](./validation-validate-decimal) · [translate](./validation-validationmessages-translate)

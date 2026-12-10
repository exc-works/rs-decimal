---
locale: fr
source_revision: e0ebce56300296b6ce57ab849d5c8e68ca33789ea299ad6643e57ed28e4408b4
translation_provenance: en-US-french-reviewed
api_id: "validation::ValidationRule"
---
# validation::ValidationRule

Évaluer une règle décimale exacte.

```rust
pub struct ValidationRule
```

## Paramètres, résultat et utilisation courante

Créez une règle avec parse(tag, parameter), puis réutilisez-la avec matches ou validate. Les paramètres sont vérifiés lors de la construction ; les handles du navigateur appartiennent à une exécution et peuvent être libérés explicitement. Les règles comparent exactement les valeurs Decimal sans conversion flottante. decimal_required vérifie l’initialisation : un zéro initialisé passe donc le test. Les règles numériques traitent un Decimal non initialisé comme un zéro à l’échelle 0. between inclut les deux bornes de lower~upper. Zéro échoue aux règles positive, negative et nonzero. max_precision vérifie l’échelle stockée, y compris les zéros finaux conservés ; cela n’implique pas required.

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="validation-validation-validationrule" locale="fr" />

## Méthodes associées

[parse](./validation-validationrule-parse) · [validate_decimal](./validation-validate-decimal) · [translate](./validation-validationmessages-translate)

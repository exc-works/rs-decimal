---
locale: fr
source_revision: 14ffb41faf581bcdb2e0fece716dabf78605f91a2833bdc130daa362a6eaa530
translation_provenance: en-US-french-reviewed
api_id: "validation::ValidationRule::parse"
---
# validation::ValidationRule::parse

Évaluer une règle décimale exacte.

```rust
fn parse (tag : & str , parameter : & str) -> Result < Self , DecimalError >
```

## Paramètres, résultat et utilisation courante

tag : &str/string, parameter : &str/string ; renvoie `Result<ValidationRule, DecimalError>`/un handle de règle. Utilisez les étiquettes complètes comme decimal_gt. Les paramètres de comparaison sont du texte décimal ; between prend lower~upper ; max_precision prend un isize non négatif. Les étiquettes inconnues, paramètres mal formés et intervalles inversés renvoient InvalidArgument. En wasm32, isize est signé sur 32 bits. Les règles sans paramètre conservent le texte du paramètre sans l’interpréter. Les règles comparent exactement les valeurs Decimal sans conversion flottante. decimal_required vérifie l’initialisation : un zéro initialisé passe donc le test. Les règles numériques traitent un Decimal non initialisé comme un zéro à l’échelle 0. between inclut les deux bornes de lower~upper. Zéro échoue aux règles positive, negative et nonzero. max_precision vérifie l’échelle stockée, y compris les zéros finaux conservés ; cela n’implique pas required.

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="validation-validation-validationrule-parse" locale="fr" />

## Méthodes associées

[parse](./validation-validationrule-parse) · [validate_decimal](./validation-validate-decimal) · [translate](./validation-validationmessages-translate)

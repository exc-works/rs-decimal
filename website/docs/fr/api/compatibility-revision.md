---
locale: fr
source_revision: fe06a21ba8369072f900e54d22adab97d44cb526b0a3e43572c1b7e794172928
translation_provenance: en-US-french-reviewed
api_id: COMPATIBILITY_REVISION
---
# COMPATIBILITY_REVISION

Consulter la révision Go amont utilisée pour les contrôles de compatibilité.

```rust
const COMPATIBILITY_REVISION: & str = "157f215733e5bd1acf71272fcdae6d99883d3ee4"
```

## Utilisation courante et sémantique

Cette &str immuable est une révision du code source, pas le commit du build Rust ou web actuel. Le navigateur lit la même constante depuis le Rust compilé. Ne l’interprétez pas comme une version de paquet ou un identifiant de déploiement.

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="type-compatibility-revision" locale="fr" />

L’exemple partagé est exécuté en Rust natif et dans le navigateur.

## Documentation associée

[Decimal](./decimal) · [NullDecimal](./nulldecimal) · [new_from_string](./decimal-new-from-string)

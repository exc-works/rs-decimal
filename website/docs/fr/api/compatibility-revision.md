---
locale: fr
source_revision: a5264fb4d8caf924f565682155c11bc55a6e22abcc8c08433364b921ebabb3e8
translation_provenance: en-US-french-reviewed
api_id: COMPATIBILITY_REVISION
---
# COMPATIBILITY_REVISION

Consulter la révision Go amont utilisée pour les contrôles de compatibilité.

```rust
const COMPATIBILITY_REVISION: & str = "c828ca07332c3c70d1ea5713c6c3a00288a51acd"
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

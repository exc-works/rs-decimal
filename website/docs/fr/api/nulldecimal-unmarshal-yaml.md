---
locale: fr
source_revision: 9ebfaa05912c2af954cd0006449c85758159f0ee2ec000868b8fc43a8c9d1338
translation_provenance: en-US-french-reviewed
api_id: "NullDecimal::unmarshal_yaml"
---
# NullDecimal::unmarshal_yaml

Décoder yaml dans une valeur existante.

```rust
fn unmarshal_yaml (& mut self , source : & str) -> Result < () , DecimalError >
```

## Paramètres, résultat et utilisation courante

source : &str/string ; modifie le récepteur et renvoie `Result<(), DecimalError>`/undefined. Rust exige yaml. Fournissez la source YAML d’origine pour conserver les guillemets, étiquettes et chiffres exacts accessibles à Rust. Le scalaire brut 012 est interprété en octal et vaut 10, tandis que "012" entre guillemets ou !!str 012 est analysé comme le décimal 12. Les étiquettes numériques, bases et traits de soulignement suivent le résolveur du cœur : 1_000 brut vaut 1000, mais "1_000" entre guillemets est invalide. Les blocs littéraux et repliés acceptent du texte décimal. Avec des guillemets, `!!float '012'` vaut 12. Les booléens et les collections sont rejetés. Seul le premier document fournit la valeur ; les documents suivants doivent néanmoins avoir une syntaxe valide. Null ou un document vide efface valid et réinitialise le Decimal interne à un zéro non initialisé. Un décodage réussi d’une entrée autre que null initialise le décimal et conserve l’échelle des valeurs numériquement non nulles. Définit valid=true. Les erreurs préservent tous les champs du récepteur et les catégories d’erreur de bibliothèque, dont Unmarshal.

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="yaml-xml-nulldecimal-unmarshal-yaml" locale="fr" />

## Méthodes associées

[unmarshal_yaml](./decimal-unmarshal-yaml) · [unmarshal_xml](./decimal-unmarshal-xml) · [unmarshal_xml_attr](./decimal-unmarshal-xml-attr)

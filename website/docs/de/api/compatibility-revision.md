---
locale: de
source_revision: fe06a21ba8369072f900e54d22adab97d44cb526b0a3e43572c1b7e794172928
translation_provenance: en-US-german-reviewed
api_id: COMPATIBILITY_REVISION
---
# COMPATIBILITY_REVISION

Die für Kompatibilitätsprüfungen verwendete Upstream-Go-Revision untersuchen.

```rust
const COMPATIBILITY_REVISION: & str = "157f215733e5bd1acf71272fcdae6d99883d3ee4"
```

## Übliche Verwendung und Semantik

Dieses unveränderliche &str bezeichnet eine Quellrevision, nicht den aktuellen Rust-/Web-Build-Commit. Der Browser liest dieselbe Konstante aus kompiliertem Rust. Sie ist weder Paketversion noch Bereitstellungskennung.

<script setup>
import MethodExample from "../../_components/MethodExample.vue";
</script>

<MethodExample id="type-compatibility-revision" locale="de" />

Das gemeinsame Beispiel läuft in nativem Rust und im Browser.

## Weiterführende Dokumentation

[Decimal](./decimal) · [NullDecimal](./nulldecimal) · [new_from_string](./decimal-new-from-string)

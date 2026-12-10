---
locale: de
source_revision: a5264fb4d8caf924f565682155c11bc55a6e22abcc8c08433364b921ebabb3e8
translation_provenance: en-US-german-reviewed
api_id: COMPATIBILITY_REVISION
---
# COMPATIBILITY_REVISION

Die für Kompatibilitätsprüfungen verwendete Upstream-Go-Revision untersuchen.

```rust
const COMPATIBILITY_REVISION: & str = "c828ca07332c3c70d1ea5713c6c3a00288a51acd"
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

# Trampas del formato `.nc` (cast, enum_tag, call void)

Sesión del 2026-12-27 (compilación directa de `.nc`).

## Qué pasó

Al escribir el parser `src/nc/parse.rs` contra `instruction_text`, tres
formatos se leyeron mal a la primera y fallaron los tests de roundtrip:

1. **`Cast`**: el formato real es `<dst>:<tipo_destino> = cast
   <tipo_origen> <reg>` — el tipo que va en el lhs **es el destino**; el
   primer tipo tras `cast` es el origen. No hay tipo tras el registro.
2. **`EnumTag`**: el enum va **primero**:
   `<dst> = enum_tag <Enum> <reg>`, no `<reg> <Enum>`.
3. **`Call` sin destino**: `call f(...)` (sin `:tipo` en el lhs y sin
   tipo tras `=`) es una llamada `void`; si hay lhs con tipo, la llamada
   debe ser `r0:T = call f(...)`. El parser rechaza el caso inconsistente
   (lhs sin tipo con destino futuro) para no generar IR inválida.

## Lección

El formato de texto de la IR vive en dos sitios que deben viajar juntos:
`to_text`/`instruction_text` (`src/nc/ir.rs`) y `parse_instruction`
(`src/nc/parse.rs`). Cualquier cambio en uno exige actualizar el otro y
pasar el test `nc_text_roundtrip_preserves_llvm_output`. Detalle completo
del formato: `docs/wiki/arquitectura/nc-directo.md`.

## Estado

- **Resuelto:** los tres formatos corregidos; roundtrip y e2e en verde.

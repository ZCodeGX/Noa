# Revisión del parche de patrones `match`

- **Fecha:** 2026-12-27
- **Tipo:** revisión
- **Área:** parser y match
- **Relacionado:** [bitácora del bug](../log/2026-12-27-bug-match-patrones.md)

## Resumen

Se corrigió una brecha de sintaxis en `match`: aunque el AST, el análisis
semántico y el backend ya manejaban patrones literales, el parser no aceptaba
literales `string`/`bool` ni números negativos. Ahora esos patrones compilan y
se ejecutan; los rangos numéricos aceptan ambos extremos con signo.

## Hallazgos

- [`parse_pattern`](../../src/parser/parser.rs#L551) reconoce ahora patrones
  `string`, `bool` y números con signo.
- [`parse_numeric_pattern`](../../src/parser/parser.rs#L606) comparte el
  análisis de literales numéricos con signo y rangos.
- [`tests/match_patterns.rs:48`](../../tests/match_patterns.rs#L48) valida
  matching de texto, booleanos, números negativos y rangos negativos.
- Los rangos conservan la semántica existente: inicio inclusivo y final
  exclusivo. El catch-all del lenguaje es `any`; los `match` escalares siguen
  necesitándolo al final.

## Verificación

- `cargo build`: correcto.
- `cargo test --test match_patterns --test env --test crypto --test url --test http --test net --test random`:
  16 pruebas correctas.
- `cargo test --lib`: 38 pruebas correctas.
- `python3 tests/security_memory.py`: correcto, cero fallos.
- `rustfmt --check tests/match_patterns.rs`: correcto.
- `cargo test` completo queda bloqueado por los fuentes autoalojados ausentes
  `noa/src/lexer.noa`, `noa/src/parser.noa` y `noa/src/lexer_dump.noa`.

## Recomendaciones

Si el fallo original correspondía a una sintaxis distinta (por ejemplo,
`match` como expresión), hará falta cubrir esa forma por separado: actualmente
`match` es una sentencia y cada brazo contiene una expresión.

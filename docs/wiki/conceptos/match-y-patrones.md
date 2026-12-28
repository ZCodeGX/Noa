# Patrones y evaluación de `match`

> Resumen: cómo el parser, el análisis semántico y el backend interpretan los
> patrones admitidos por `match`.

## Contenido

El parser produce `Pattern::Literal` para literales numéricos, de texto y
booleanos; los numéricos pueden llevar signo. `Pattern::Range` acepta extremos
numéricos con signo ([parser](../../../src/parser/parser.rs#L551),
[parseo numérico](../../../src/parser/parser.rs#L606)).

```noa
match method {
    "GET" => print("lectura"),
    "POST" => print("escritura"),
    any => print("otro")
}

match temperature {
    -5..0 => print("bajo cero"),
    any => print("resto")
}
```

Los rangos incluyen el extremo inicial y excluyen el final. El análisis
semántico requiere que un `match` de enum cubra sus variantes o tenga un
catch-all; para tipos escalares también exige un brazo final catch-all, porque
no calcula cobertura de todos sus posibles valores
([análisis](../../../src/semantic/semantic.rs#L419)).

En un patrón identificador, el nombre es un binding del valor sujeto; no es
una constante del mismo nombre. `any` es el catch-all sin binding. Cada cuerpo
de brazo sigue siendo una expresión. El backend compara patrones de texto
mediante `strcmp` y baja rangos como comparación inferior inclusiva y superior
exclusiva ([bajada](../../../src/nc/ir.rs#L489),
[comparación de texto](../../../src/llvm/ir_generator.rs#L585)).

## Límites y advertencias

- Los patrones de rango solo se admiten para enteros.
- Aunque booleanos y texto admiten patrones literales, el análisis todavía
  exige catch-all para tipos que no son enum.
- Los patrones no aceptan expresiones arbitrarias; para condiciones complejas
  usa un binding con guarda o una expresión dentro del cuerpo.

## Relacionado

- Manual: [`GUIA_NOA.md`](../../GUIA_NOA.md)
- Referencia sintáctica: [`REFERENCIA.md`](../../REFERENCIA.md)
- Pruebas: [`tests/match_patterns.rs`](../../../tests/match_patterns.rs#L48)

---

- **Estado:** vigente
- **Última revisión:** 2026-12-27

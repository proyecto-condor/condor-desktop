# `tests`

Pruebas unitarias en cada crate. Aquí va lo que cruza crates:

| Carpeta | Qué va |
|---|---|
| [`fixtures/`](fixtures/) | Listas firmadas de prueba y consultas DNS grabadas (dominios `*.test`). |
| [`e2e/`](e2e/) | Resolver real contra un servidor falso: consulta bloqueada, permitida y caída del upstream. |

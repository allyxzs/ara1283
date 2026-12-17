<p align="center"><img src="assets/demo.gif" alt="ARA 1283 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1283 logo" width="120"></p>

# ARA 1283 — Asistente de Reuniones

**Notas crudas entran, acta estructurada y acciones con responsable salen — la cola repetitiva de las reuniones, automatizada solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1283/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1283 automatiza tareas repetitivas de reuniones: a partir de líneas de notas con prefijos `DECISION:`, `ACTION: @responsable tarea by AAAA-MM-DD`, `RISK:` y preguntas terminadas en `?` (grafías PT/ES también aceptadas), arma el acta estructurada, marca acciones atrasadas y sin responsable, puntúa la preparación de la reunión (agenda, tamaño de la sala, duración, notas), genera lista de preparación y borrador de seguimiento listo para copiar, y estima los minutos repetitivos automatizados por año según la recurrencia (once/weekly/biweekly/monthly).

- UI verde lima como cadena de automatización: capturar → extraer → asignar → enviar
- Detección de atrasos / sin fecha / sin responsable contra la fecha de referencia fija
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1283](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1283 demo
./bin/ara1283 automate exemplo/reunioes.json
./bin/ara1283 grafico assets/grafico.svg
./bin/ara1283 serve   # http://127.0.0.1:12830
make check
```

## Demo determinista

```text
ARA 1283 — Meeting Assistant (demo, 2026-12-17)
- Weekly product sync      weekly  6p  45min readiness 100 (ready) decisions 1 actions 3 questions 1 -> 1508 min/yr automated
    @ana prepare release notes [2026-12-19]
    @bruno review pricing page [2026-12-15] OVERDUE
- Design critique          biweekly 14p  90min readiness  50 (unprepared) decisions 1 actions 1 questions 1 -> 546 min/yr automated
4 meetings · 4 decisions · 6 actions (1 overdue, 1 without due date) · 3 open questions · mean readiness 75.0 · 2336 min/yr automated
```

## Entrada de ejemplo

Datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión. Mira [`exemplo/`](exemplo/)

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1283","porta":12830}` |
| GET | `/api/demo` | acta de la demo determinista |
| POST | `/api/automate` | automatizar `{"meetings":[...]}` (agenda + líneas de notas) |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus notas de reunión nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es un organizador local que lee los prefijos que escribes. **No** graba, no transcribe ni envía nada, los minutos ahorrados son una estimación transparente (12 min de redacción + 4/acción + 3/decisión + 2/pregunta por ocurrencia) y no sustituye el juicio humano sobre lo realmente acordado.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).

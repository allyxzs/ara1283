<p align="center"><img src="assets/demo.gif" alt="ARA 1283 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1283 logo" width="120"></p>

# ARA 1283 — Assistente de Reuniões

**Notas brutas entram, ata estruturada e ações com dono saem — a cauda repetitiva das reuniões, automatizada só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1283/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1283 automatiza tarefas repetitivas de reuniões: a partir de linhas de notas com prefixos `DECISION:`, `ACTION: @dono tarefa by AAAA-MM-DD`, `RISK:` e perguntas terminadas em `?` (grafias PT/ES também aceitas), monta a ata estruturada, sinaliza ações atrasadas e sem dono, pontua o preparo da reunião (pauta, tamanho da sala, duração, notas), gera checklist de preparação e rascunho de follow-up pronto para copiar, e estima os minutos repetitivos automatizados por ano conforme a recorrência (once/weekly/biweekly/monthly).

- UI em verde-limão como esteira de automação: capturar → extrair → atribuir → enviar
- Detecção de atrasos / sem prazo / sem dono contra a data de referência fixa
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1283](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1283 demo
./bin/ara1283 automate exemplo/reunioes.json
./bin/ara1283 grafico assets/grafico.svg
./bin/ara1283 serve   # http://127.0.0.1:12830
make check
```

## Demo determinística

```text
ARA 1283 — Meeting Assistant (demo, 2026-12-17)
- Weekly product sync      weekly  6p  45min readiness 100 (ready) decisions 1 actions 3 questions 1 -> 1508 min/yr automated
    @ana prepare release notes [2026-12-19]
    @bruno review pricing page [2026-12-15] OVERDUE
- Design critique          biweekly 14p  90min readiness  50 (unprepared) decisions 1 actions 1 questions 1 -> 546 min/yr automated
4 meetings · 4 decisions · 6 actions (1 overdue, 1 without due date) · 3 open questions · mean readiness 75.0 · 2336 min/yr automated
```

## Entrada de exemplo

Dados fictícios e fixos (data de referência 2026-12-17), totalmente offline. Veja [`exemplo/`](exemplo/)

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1283","porta":12830}` |
| GET | `/api/demo` | ata da demo determinística |
| POST | `/api/automate` | automatizar `{"meetings":[...]}` (pauta + linhas de notas) |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Suas notas de reunião nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É um organizador local que lê os prefixos que você escreve. **Não** grava, não transcreve e não envia nada, os minutos economizados são estimativa transparente (12 min de redação + 4/ação + 3/decisão + 2/pergunta por ocorrência) e não substitui o julgamento humano sobre o que foi realmente combinado.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).

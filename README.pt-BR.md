# ARA 1033 — Guardião de Biodiversidade

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demo do ARA 1033](assets/demo.gif)

<img src="assets/logo.svg" alt="Logo do ARA 1033" width="120">

> **Proteja a reserva antes que o risco vire perda.** Uma matriz local e
> privada de riscos à biodiversidade — perda de habitat, espécies
> invasoras, caça ilegal e estresse climático pontuados probabilidade ×
> impacto, com semáforos, ações de prevenção priorizadas e alertas por
> limiar.

## O que faz

O ARA 1033 (Biodiversity Guardian) ajuda a equipe de uma reserva a ver,
num relance, onde a biodiversidade corre mais risco e o que fazer
primeiro:

- **Matriz de riscos** de quatro fatores — perda de habitat, espécies
  invasoras, caça ilegal e estresse climático. Cada fator é pontuado
  **probabilidade (1–5) × impacto (1–5)** = risco 1–25, normalizado para
  0–100, com semáforo verde / amarelo / vermelho (baixo < 8, médio
  8–14, alto ≥ 15).
- **Risco geral da reserva** (0–100): 60% da média dos fatores + 40% do
  pior fator, para um fator crítico não se esconder atrás de três calmos.
- **Ações de prevenção priorizadas**: duas ações concretas por fator,
  ordenadas pelo risco, do maior para o menor.
- **Alertas por limiar**: todo fator igual ou acima do limiar de alerta
  (padrão 60/100) é sinalizado.
- **Trilíngue**: inglês (padrão), português e espanhol — interface web
  completa com seletor EN/PT/ES e preferência salva, saída da CLI
  localizada com `--lang en|pt|es` e estes três READMEs.

Tudo roda **local e privado** em `127.0.0.1:10330`, em Rust só com a
biblioteca padrão e zero crates externas. Sem conta, sem telemetria,
sem CDN.

## Exemplo real (demo determinística)

```bash
./bin/ara1033 demo
./bin/ara1033 proteger exemplo/reserva.json          # inglês
./bin/ara1033 proteger exemplo/reserva.json --lang pt
./bin/ara1033 proteger exemplo/reserva.json --lang es
```

A reserva da demo, *Vale do Amanhecer Reserve* (12.500 ha, 342 espécies
monitoradas, data de referência 2026-12-17), pontua:

| Fator | Probabilidade × Impacto | Risco /100 | Semáforo |
|---|---|---|---|
| Perda de habitat | 3 × 4 = 12 | 48 | 🟡 amarelo |
| Espécies invasoras | 4 × 4 = 16 | 64 | 🔴 vermelho |
| Caça ilegal | 2 × 5 = 10 | 40 | 🟡 amarelo |
| Estresse climático | 3 × 5 = 15 | 60 | 🔴 vermelho |

**Risco geral: 57/100 (amarelo).** Alertas no limiar 60: espécies
invasoras e estresse climático. Primeiras ações de prevenção: vistoriar
pontos de entrada e remover invasoras antes da frutificação; proteger
refúgios de água e corredores de sombra na seca.

A entrada é um objeto JSON plano (veja [`exemplo/reserva.json`](exemplo/reserva.json)):

```json
{"reserva": "Vale do Amanhecer Reserve", "area_ha": 12500,
 "especies_monitoradas": 342,
 "habitat_probabilidade": 3, "habitat_impacto": 4,
 "invasoras_probabilidade": 4, "invasoras_impacto": 4,
 "caca_probabilidade": 2, "caca_impacto": 5,
 "clima_probabilidade": 3, "clima_impacto": 5,
 "limiar_alerta": 60}
```

## Print e gráfico

![Painel do ARA 1033](assets/print.png)

![Gráfico de riscos gerado pelo agente](assets/grafico.svg)

## Como rodar

Requisitos: toolchain Rust (`cargo`). Nenhuma dependência para baixar.

```bash
make build          # cargo build --release
make demo           # demo determinística offline (JSON)
make serve          # interface web em http://127.0.0.1:10330
make grafico        # regenera assets/grafico.svg
make test           # cargo test
make check          # testes + demo + proteger (3 idiomas) + diff do gráfico
```

Ou direto:

```bash
./bin/ara1033 --version
./bin/ara1033 serve            # depois abra http://127.0.0.1:10330
./bin/ara1033 grafico          # escreve assets/grafico.svg
```

Na interface web, mova os controles de probabilidade/impacto de cada
fator, ajuste o limiar de alerta e aperte **Avaliar e proteger** — a
matriz, o risco geral, os alertas e as ações priorizadas atualizam na
hora. Troque EN/PT/ES nas pílulas do topo; a escolha fica salva.

## API (só local, 127.0.0.1:10330)

| Rota | Descrição |
|---|---|
| `GET /` | Painel trilíngue (EN padrão, PT, ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1033","porta":10330}` |
| `GET /api/demo` | Avaliação da demo em JSON (`?lang=en\|pt\|es`) |
| `POST /api/proteger` | Avalia uma reserva a partir de JSON plano (`?lang=…`) |

## Testes

```bash
make check
```

Testes unitários cobrem as faixas do semáforo, os valores da demo
(riscos 12/16/10/15, geral 57, alertas invasoras + clima), a
priorização das ações, limiar configurável, validação e os três
idiomas. Testes de integração cobrem o núcleo da API JSON, o gráfico
determinístico, a página trilíngue (mesmo conjunto de chaves i18n em
EN/PT/ES, seletor, preferência salva, inglês padrão) e que os três
READMEs existem e se linkam.

## Privacidade

Local e privado por desenho: o servidor escuta só em `127.0.0.1:10330`,
nada é enviado para lugar nenhum, sem conta, telemetria ou asset
externo. Os dados da sua reserva nunca saem da sua máquina.

## Limites honestos

- Esta é uma **avaliação ilustrativa** baseada nas pontuações de
  probabilidade e impacto que *você* informa. Ela **não substitui** a
  gestão ambiental oficial, levantamentos de campo, monitoramento
  científico nem órgãos de fiscalização, e não detecta ameaças sozinha.
- As pontuações são um apoio de planejamento para priorizar prevenção,
  não uma medida de dano ecológico real nem um relatório legal ou
  científico.
- O catálogo de ações é orientação genérica; adapte com especialistas
  locais.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).

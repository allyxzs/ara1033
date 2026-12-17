# ARA 1033 — Guardián de la Biodiversidad

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demo de ARA 1033](assets/demo.gif)

<img src="assets/logo.svg" alt="Logo de ARA 1033" width="120">

> **Proteja la reserva antes de que el riesgo se convierta en pérdida.**
> Una matriz local y privada de riesgos para la biodiversidad — pérdida
> de hábitat, especies invasoras, caza furtiva y estrés climático
> puntuados probabilidad × impacto, con semáforos, acciones de
> prevención priorizadas y alertas por umbral.

## Qué hace

ARA 1033 (Biodiversity Guardian) ayuda al equipo de una reserva a ver,
de un vistazo, dónde la biodiversidad corre más riesgo y qué hacer
primero:

- **Matriz de riesgos** de cuatro factores — pérdida de hábitat,
  especies invasoras, caza furtiva y estrés climático. Cada factor se
  puntúa **probabilidad (1–5) × impacto (1–5)** = riesgo 1–25,
  normalizado a 0–100, con semáforo verde / amarillo / rojo (bajo < 8,
  medio 8–14, alto ≥ 15).
- **Riesgo general de la reserva** (0–100): 60% del promedio de los
  factores + 40% del peor factor, para que un factor crítico no se
  esconda detrás de tres tranquilos.
- **Acciones de prevención priorizadas**: dos acciones concretas por
  factor, ordenadas por riesgo, de mayor a menor.
- **Alertas por umbral**: todo factor igual o superior al umbral de
  alerta (predeterminado 60/100) queda señalado.
- **Trilingüe**: inglés (predeterminado), portugués y español —
  interfaz web completa con selector EN/PT/ES y preferencia guardada,
  salida de CLI localizada con `--lang en|pt|es` y estos tres READMEs.

Todo funciona **local y privado** en `127.0.0.1:10330`, en Rust solo
con la biblioteca estándar y cero crates externos. Sin cuenta, sin
telemetría, sin CDN.

## Ejemplo real (demo determinista)

```bash
./bin/ara1033 demo
./bin/ara1033 proteger exemplo/reserva.json          # inglés
./bin/ara1033 proteger exemplo/reserva.json --lang pt
./bin/ara1033 proteger exemplo/reserva.json --lang es
```

La reserva de la demo, *Vale do Amanhecer Reserve* (12.500 ha, 342
especies monitoreadas, fecha de referencia 2026-12-17), puntúa:

| Factor | Probabilidad × Impacto | Riesgo /100 | Semáforo |
|---|---|---|---|
| Pérdida de hábitat | 3 × 4 = 12 | 48 | 🟡 amarillo |
| Especies invasoras | 4 × 4 = 16 | 64 | 🔴 rojo |
| Caza furtiva | 2 × 5 = 10 | 40 | 🟡 amarillo |
| Estrés climático | 3 × 5 = 15 | 60 | 🔴 rojo |

**Riesgo general: 57/100 (amarillo).** Alertas en el umbral 60:
especies invasoras y estrés climático. Primeras acciones de
prevención: inspeccionar puntos de entrada y retirar invasoras antes
de fructificar; proteger refugios de agua y corredores de sombra en la
sequía.

La entrada es un objeto JSON plano (vea [`exemplo/reserva.json`](exemplo/reserva.json)):

```json
{"reserva": "Vale do Amanhecer Reserve", "area_ha": 12500,
 "especies_monitoradas": 342,
 "habitat_probabilidade": 3, "habitat_impacto": 4,
 "invasoras_probabilidade": 4, "invasoras_impacto": 4,
 "caca_probabilidade": 2, "caca_impacto": 5,
 "clima_probabilidade": 3, "clima_impacto": 5,
 "limiar_alerta": 60}
```

## Captura y gráfico

![Panel de ARA 1033](assets/print.png)

![Gráfico de riesgos generado por el agente](assets/grafico.svg)

## Cómo ejecutar

Requisitos: toolchain de Rust (`cargo`). Ninguna dependencia que bajar.

```bash
make build          # cargo build --release
make demo           # demo determinista offline (JSON)
make serve          # interfaz web en http://127.0.0.1:10330
make grafico        # regenera assets/grafico.svg
make test           # cargo test
make check          # pruebas + demo + proteger (3 idiomas) + diff del gráfico
```

O directamente:

```bash
./bin/ara1033 --version
./bin/ara1033 serve            # luego abra http://127.0.0.1:10330
./bin/ara1033 grafico          # escribe assets/grafico.svg
```

En la interfaz web, mueva los controles de probabilidad/impacto de
cada factor, ajuste el umbral de alerta y pulse **Evaluar y proteger**
— la matriz, el riesgo general, las alertas y las acciones priorizadas
se actualizan al instante. Cambie EN/PT/ES con las píldoras superiores;
la elección queda guardada.

## API (solo local, 127.0.0.1:10330)

| Ruta | Descripción |
|---|---|
| `GET /` | Panel trilingüe (EN predeterminado, PT, ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1033","porta":10330}` |
| `GET /api/demo` | Evaluación de la demo en JSON (`?lang=en\|pt\|es`) |
| `POST /api/proteger` | Evalúa una reserva desde JSON plano (`?lang=…`) |

## Pruebas

```bash
make check
```

Las pruebas unitarias cubren las bandas del semáforo, los valores de la
demo (riesgos 12/16/10/15, general 57, alertas invasoras + clima), la
priorización de acciones, umbral configurable, validación y los tres
idiomas. Las pruebas de integración cubren el núcleo de la API JSON, el
gráfico determinista, la página trilingüe (mismo conjunto de claves
i18n en EN/PT/ES, selector, preferencia guardada, inglés
predeterminado) y que los tres READMEs existen y se enlazan.

## Privacidad

Local y privado por diseño: el servidor escucha solo en
`127.0.0.1:10330`, nada se envía a ningún sitio, sin cuenta, telemetría
ni recursos externos. Los datos de su reserva nunca salen de su máquina.

## Límites honestos

- Esta es una **evaluación ilustrativa** basada en las puntuaciones de
  probabilidad e impacto que *usted* introduce. **No sustituye** la
  gestión ambiental oficial, los estudios de campo, el monitoreo
  científico ni los organismos de fiscalización, y no detecta amenazas
  por sí sola.
- Las puntuaciones son una ayuda de planificación para priorizar la
  prevención, no una medida del daño ecológico real ni un informe legal
  o científico.
- El catálogo de acciones es orientación genérica; adáptelo con
  especialistas locales.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Vea [LICENSE](LICENSE).

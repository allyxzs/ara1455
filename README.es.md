<p align="center"><img src="assets/demo.gif" alt="Demo ARA 1455" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo ARA 1455" width="120"></p>

# ARA 1455 — Cartógrafo del Cinturón de Kuiper

**Cartógrafo de objetos y resonancias del cinturón de Kuiper: un mapa de dispersión del cinturón, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1455/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1455 mapea diez objetos transneptunianos famosos (Pluto, Eris, Makemake, Haumea, Quaoar, Orcus, Sedna, Gonggong, Varuna, Ixion) a partir de sus elementos orbitales reales aproximados — semieje mayor `a` (UA), excentricidad `e`, inclinación `i` (grados). Para cada objeto calcula perihelio `q = a(1−e)`, afelio `Q = a(1+e)`, período de Kepler `P = a^1.5` años, la resonancia de Neptuno más cercana (3:2 ≈ 39.4 UA, 2:1 ≈ 47.8 UA, 5:2 ≈ 55.4 UA) y una clase dinámica — clásico, resonante, dispersado o desprendido — además de estadísticas por clase.

- Mapa de dispersión interactivo del cinturón (a × e, escala log) con bandas de resonancia, píldoras de filtro por clase y detalle al hacer clic
- Clasificación por bandas transparentes de a/e/q (desprendido: q ≥ 40 UA y a ≥ 75 UA; resonante: hasta 1.2 UA del centro de una resonancia; dispersado: e > 0.30; en caso contrario clásico)
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1455](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externas)

```bash
./bin/ara1455 demo
./bin/ara1455 map exemplo/objetos.json
./bin/ara1455 grafico assets/grafico.svg
./bin/ara1455 serve   # http://127.0.0.1:14550
make check
```

## Demo determinista

```text
ARA 1455 — Kuiper Belt Mapper (demo, 2026-12-18)
- Orcus      a   39.40 AU  e 0.227  i 20.57°  q  30.46  Q   48.34  P    247.3 yr  resonant   3:2
- Pluto      a   39.48 AU  e 0.249  i 17.16°  q  29.65  Q   49.31  P    248.1 yr  resonant   3:2
- Sedna      a  506.00 AU  e 0.845  i 11.93°  q  78.43  Q  933.57  P  11382.2 yr  detached
10 objects · 4 classical · 3 resonant · 2 scattered · 1 detached · widest aphelion Sedna
```

## Ejemplo de entrada

Mira [`exemplo/`](exemplo/) — elementos orbitales publicados aproximados, fijos para una demo determinista sin conexión (fecha de referencia 2026-12-18).

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1455","porta":14550}` |
| GET | `/api/demo` | mapa de la demo determinista |
| POST | `/api/map` | mapea `{"objects":[...]}` (a en UA, e, i en grados) |

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Los elementos orbitales son valores publicados aproximados y la clase dinámica es una heurística transparente por bandas de a/e/q — la proximidad al centro de una resonancia no prueba libración resonante, que exige integración numérica. No es una efeméride y no sustituye los datos del Minor Planet Center.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).

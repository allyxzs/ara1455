<p align="center"><img src="assets/demo.gif" alt="Demo ARA 1455" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo ARA 1455" width="120"></p>

# ARA 1455 — Mapeador do Cinturão de Kuiper

**Mapeador de objetos e ressonâncias do cinturão de Kuiper: um mapa de dispersão do cinturão, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1455/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1455 mapeia dez objetos transnetunianos famosos (Pluto, Eris, Makemake, Haumea, Quaoar, Orcus, Sedna, Gonggong, Varuna, Ixion) a partir dos seus elementos orbitais reais aproximados — semieixo maior `a` (UA), excentricidade `e`, inclinação `i` (graus). Para cada objeto calcula periélio `q = a(1−e)`, afélio `Q = a(1+e)`, período de Kepler `P = a^1.5` anos, a ressonância de Netuno mais próxima (3:2 ≈ 39.4 UA, 2:1 ≈ 47.8 UA, 5:2 ≈ 55.4 UA) e uma classe dinâmica — clássico, ressonante, espalhado ou desprendido — além de estatísticas por classe.

- Mapa de dispersão interativo do cinturão (a × e, escala log) com faixas de ressonância, pílulas de filtro por classe e detalhe ao clicar
- Classificação por faixas transparentes de a/e/q (desprendido: q ≥ 40 UA e a ≥ 75 UA; ressonante: até 1.2 UA do centro de uma ressonância; espalhado: e > 0.30; caso contrário clássico)
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1455](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1455 demo
./bin/ara1455 map exemplo/objetos.json
./bin/ara1455 grafico assets/grafico.svg
./bin/ara1455 serve   # http://127.0.0.1:14550
make check
```

## Demo determinística

```text
ARA 1455 — Kuiper Belt Mapper (demo, 2026-12-18)
- Orcus      a   39.40 AU  e 0.227  i 20.57°  q  30.46  Q   48.34  P    247.3 yr  resonant   3:2
- Pluto      a   39.48 AU  e 0.249  i 17.16°  q  29.65  Q   49.31  P    248.1 yr  resonant   3:2
- Sedna      a  506.00 AU  e 0.845  i 11.93°  q  78.43  Q  933.57  P  11382.2 yr  detached
10 objects · 4 classical · 3 resonant · 2 scattered · 1 detached · widest aphelion Sedna
```

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — elementos orbitais publicados aproximados, fixos para uma demo determinística offline (data de referência 2026-12-18).

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1455","porta":14550}` |
| GET | `/api/demo` | mapa da demo determinística |
| POST | `/api/map` | mapeia `{"objects":[...]}` (a em UA, e, i em graus) |

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Os elementos orbitais são valores publicados aproximados e a classe dinâmica é uma heurística transparente por faixas de a/e/q — proximidade do centro de uma ressonância não prova libração ressonante, que exige integração numérica. Não é efeméride e não substitui os dados do Minor Planet Center.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).

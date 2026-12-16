# ARA 835 — Mapas Ilustrados

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> *Desenrole o pergaminho: sua cidade, seu mundo, sua trilha.*

Mapas desenhados de cidades, mundos e trilhas, gerados na sua máquina:
você entrega os pontos de interesse em JSON e o ARA 835 desenha um mapa
SVG em pergaminho — rio sinuoso, ruas de terra, arvoredos, alfinetes
numerados, trilha tracejada, legenda e rosa dos ventos. Local e
privado, sem nuvem, sem conta, sem telemetria. Rust, só biblioteca
padrão, zero crates externas.

## O que ele faz

- **Mapa procedural em SVG** a partir de pontos `{nome, x, y, tipo}`
  (x/y de 0 a 100), com rio, colinas e arvoredos desenhados de forma
  determinística a partir do título.
- **Trilha destacada**: a lista `rota` vira o caminho tracejado
  vermelho, com distância por trecho e total (escala ilustrada:
  100 unidades do mapa = 12 km).
- **Legenda e rosa dos ventos** automáticas, ícones por tipo de ponto
  (marco, agua, natureza, comida, hospedagem, mirante).
- **Validação honesta**: ponto fora do mapa, duplicado ou rota citando
  nome desconhecido gera erro claro, sem desenhar nada pela metade.

## Demonstração

`./bin/ara835 demo` (saída real, determinística e offline):

```text
Mapa ilustrado: Vila do Farol (6 pontos)
  1. Praça da Matriz [marco] em (22, 38)
  2. Mercado Velho [comida] em (38, 55)
  3. Ponte de Pedra [agua] em (55, 68)
  4. Mirante do Vento [mirante] em (72, 30)
  5. Farol [marco] em (88, 18)
  6. Pousada da Figueira [hospedagem] em (30, 78)
Trilha: Praça da Matriz → Mercado Velho → Ponte de Pedra → Mirante do Vento → Farol
  Praça da Matriz → Mercado Velho: 2.80 km
  Mercado Velho → Ponte de Pedra: 2.57 km
  Ponte de Pedra → Mirante do Vento: 5.00 km
  Mirante do Vento → Farol: 2.40 km
Distância total da trilha: 12.77 km
SVG da demo: 10118 bytes (use `mapa exemplo/mapa-demo.json`)
```

![print da interface](assets/print.png)

![gráfico de trechos](assets/grafico.svg)

## Como rodar

Requer Rust (`cargo`). Sem dependências para baixar.

```sh
./bin/ara835 demo                                  # demonstração
./bin/ara835 mapa exemplo/mapa-demo.json mapa.svg  # gera o seu mapa
./bin/ara835 grafico assets/grafico.svg            # gráfico de trechos
./bin/ara835 serve                                 # http://127.0.0.1:8350
make check                                         # testes + conferências
```

Na página, o mapa é um pergaminho desenrolado com rolos nas laterais:
edite o JSON dos pontos, clique em “Desenrolar o mapa” e o SVG é
redesenhado na hora.

Formato do JSON: veja `exemplo/mapa-demo.json` — `titulo`, `pontos`
(nome, x, y, tipo) e `rota` opcional com os nomes na ordem da trilha.

## API local

Servidor só em `127.0.0.1:8350`:

| Rota | O que devolve |
|---|---|
| `GET /` | página do pergaminho |
| `GET /api/health` | `{"ok":true,"agente":"ara835","porta":8350}` |
| `GET /api/demo` | resumo JSON da Vila do Farol |
| `POST /api/mapa` | corpo = JSON do mapa; devolve o SVG (ou erro 400) |

## Testes

```sh
cargo test   # 6 testes de integração
```

Cobrem leitura/validação do JSON, distância da trilha, presença de
legenda/rosa/trilha no SVG, determinismo da demo e do gráfico e as
rotas do servidor (health, demo, POST, página, 404).

## Privacidade

Tudo roda na sua máquina: o servidor escuta só em `127.0.0.1`, não há
rede externa, CDN nem telemetria, e os seus pontos de interesse nunca
saem daqui. As distâncias são da escala ilustrada do desenho — para
navegação de verdade, use um mapa cartográfico.

## Licença

MIT © 2026 allyxzs. Veja `LICENSE`.

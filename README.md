# ARA 274 — Diáspora Conectada

![Demonstração do ARA 274](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo: globo com arco ligando a terra natal a quem vive fora">

**Vínculos de quem vive fora do país — fusos, rituais e a terra natal por perto.**

O ARA 274 organiza a comunidade de quem mora longe: para cada pessoa,
calcula a janela de ligação em que ela e a terra natal estão acordadas
(9h–21h dos dois lados — em fusos muito distantes, são duas janelinhas),
ordena os rituais com data (aniversário da mãe, festa junina da
comunidade, chamada de domingo) pelo que vem primeiro e pontua vínculos
entre membros da mesma origem. É Rust só com biblioteca padrão, local e
determinístico: nenhum contato externo é feito.

## O que ele faz

- **Janelas de ligação por fuso** — hora local de quem está fora × hora
  na terra natal, sem conta de cabeça (Nagoya, por exemplo, tem duas
  janelas: 09:00–10:00 e 21:00–22:00).
- **Rituais próximos** — próxima ocorrência de cada data anual, com os
  dias que faltam a partir da referência, virando o ano quando preciso.
- **Vínculos da comunidade** — interesses em comum, proximidade de fuso
  e mesmo país de residência viram pontos.
- **Faixa de fusos** — dashboard azul profundo com a faixa UTC pintada:
  amarelo onde é dia na terra natal; verde/amarelo discretos nos acentos.
- **Segredos mascarados** — tokens/senhas em campos livres saem `••••`.

## Demonstração (valores conferidos)

A demo usa 6 pessoas fictícias brasileiras morando em 5 países (Portugal
×2, Canadá, Japão, Alemanha e Austrália), referência 2026-12-16:

```console
$ ./bin/ara274 demo
```

Resultado: **9 rituais mapeados**; o próximo é o **aniversário do pai da
Larissa (Sydney), em 2026-12-18 — faltam 2 dias**, seguido do
aniversário da mãe da Beatriz (Lisboa, 4 dias). Janelas de ligação:
Beatriz 12:00–22:00, Rafael (Toronto) 09:00–20:00, Camila (Nagoya)
09:00–10:00 e 21:00–22:00, Larissa (Sydney) 09:00–12:00. Vínculo mais
forte: **Beatriz × Felipe (85 pontos)** — festa junina e forró em comum,
ambos em Portugal.

![Interface: faixa de fusos azul profundo com rituais](assets/print.png)

![Gráfico da demo](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (cargo). Sem crates externas — nada é baixado.

```bash
./bin/ara274 demo                          # simulação local offline
./bin/ara274 vinculos exemplo/comunidade.json
./bin/ara274 grafico                       # regenera assets/grafico.svg
./bin/ara274 serve                         # http://127.0.0.1:2740
./bin/ara274 --version
```

A entrada é um JSON com `fuso_origem` (deslocamento UTC da terra natal)
e `membros`: `nome`, `pais_atual`, `cidade_atual`, `origem`, `fuso`,
`interesses` e `rituais` (`nome`, `mes`, `dia`).

## Interface web

`./bin/ara274 serve` sobe o painel em **http://127.0.0.1:2740** (somente
localhost): faixa de fusos, janelas de ligação, rituais próximos e um
formulário para colar sua comunidade em JSON.

API JSON local:

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok": true, "agente": "ara274", "porta": 2740}` |
| `GET /api/demo` | painel, rituais e vínculos da demo (simulação local) |
| `POST /api/vinculos` | corpo `{"fuso_origem": -3, "membros": [...]}` → análise completa |

## Testes

```bash
make test    # cargo test: núcleo, fusos, rituais, servidor
make check   # testes + grafico byte a byte + demo + exemplo
```

## Privacidade

Local e privado por construção: a lista é lida do seu disco ou do
formulário local, a interface escuta só em `127.0.0.1` e a ferramenta
não fala com ninguém — quem liga é você, na janela que ela calculou.
Sem contas, sem telemetria, sem nuvem.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).

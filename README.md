# rasura

[![ci](https://github.com/StaffeToxic/rasura/actions/workflows/ci.yml/badge.svg)](https://github.com/StaffeToxic/rasura/actions/workflows/ci.yml)
[![licença: MIT](https://img.shields.io/badge/licen%C3%A7a-MIT-blue.svg)](LICENSE)

**O DANFE molhou, o boleto rasgou, o papel térmico apagou. Quais dígitos estavam ali?**

O rasura recupera dígitos ilegíveis de notas fiscais, boletos e contas usando os dígitos verificadores.
Ele diz quantas leituras são possíveis, lista cada uma e aponta qual dígito vale a pena olhar de novo.
Rust puro, sem dependências e sem acesso à rede.

![rasura recuperando um boleto com seis dígitos ilegíveis a partir do vencimento](docs/demo.svg)

**[Abra no navegador](https://staffetoxic.github.io/rasura/)**, sem instalar nada. A conta é feita no seu aparelho e
nada do que você digita é enviado.

## Instalação

Para usar no terminal ou ler arquivos inteiros:

```sh
cargo install --git https://github.com/StaffeToxic/rasura
```

## Uso

| Comando | Documento | Posições |
|---|---|---|
| `rasura nfe` | chave de acesso de NF-e, NFC-e, CT-e, CT-e OS e MDF-e | 44 |
| `rasura boleto` | linha digitável de boleto bancário | 47 |
| `rasura conta` | linha digitável de água, luz, tributos e afins | 48 |

Use `?` para um dígito ilegível e `[38]` para "3 ou 8". Espaços, pontos e traços são ignorados.

```sh
# tudo o que você souber do documento reduz as possibilidades
rasura boleto "0019050095 4014481606? 0680935031? 3 ????0000000100" --vencimento 2007-12-31
rasura nfe "<chave>" --cnpj 33.009.911/0025-06 --modelo 55
rasura conta "<linha>" --valor 123,45

# a leitura está completa, mas o dígito verificador não fecha
rasura nfe "<chave>" --corrigir 2

# um arquivo inteiro: uma leitura por linha, um JSON por linha
rasura nfe - < chaves.txt > respostas.jsonl
```

No modo `--corrigir`, trocar dígitos parecidos (3 e 8, 1 e 7) custa 1 e qualquer outra troca custa 2.
O CNPJ alfanumérico é aceito em chaves a partir de julho de 2026; com `--alfanumerico`, um `?` no CNPJ também pode ser letra.

| Saída | Significado |
|---|---|
| 0 | resposta única |
| 1 | nenhuma leitura possível |
| 2 | uso incorreto |
| 3 | mais de uma resposta (ou, em lote, alguma linha sem resposta única) |

## Como funciona

Testar cada combinação fica inviável com poucos dígitos perdidos: doze já são um trilhão. O rasura percorre o
código uma posição por vez e guarda só os restos das divisões que formam os dígitos verificadores. Leituras
com os mesmos restos são contadas juntas, então até um código todo apagado é contado sem força bruta.

As regras de cada campo também eliminam opções: código da UF, mês de emissão, modelo, número diferente de zero.
Os testes comparam a contagem com a força bruta, usando um validador escrito à parte.

## Limites

> [!IMPORTANT]
> Dígito verificador correto não prova que o documento existe. Mesmo uma resposta única pode estar errada,
> principalmente com `--corrigir`. Confirme na SEFAZ ou no banco antes de usar ou pagar.

- Chaves com emitente pessoa física (CPF) não são tratadas, de propósito.
- As regras foram conferidas nos documentos oficiais listados em
  [`specs/003-official-rules`](specs/003-official-rules/research.md). Não houve teste com lotes de documentos reais.

## Página web

A página em [`web/`](web/) usa o mesmo código Rust, compilado para WebAssembly sem dependências. O teste compara a
resposta dela com a da linha de comando.

```sh
rustup target add wasm32-unknown-unknown
web/build.sh && cargo build --release
node --test web/test.mjs
python -m http.server --directory _site
```

As decisões e a pesquisa de projetos parecidos estão em [`specs/`](specs/).

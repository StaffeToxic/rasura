# 001: recuperação de dígitos ilegíveis

**Objetivo.** Dada uma chave de acesso de DF-e (44 posições) ou linha digitável de boleto (47) com posições
ilegíveis, contar e listar todas as leituras possíveis e dizer qual posição vale a pena reexaminar.

## Contrato
- Entrada: dígito lido, `?` (ilegível), `[38]` (é um destes). Separadores são ignorados.
- Contagem exata por programação dinâmica sobre os resíduos dos DVs, sem força bruta (satura em u128).
- `--corrigir N`: admite erros de leitura; troca entre dígitos parecidos custa 1, qualquer outra custa 2.
- Saída: 0 = resposta única, 1 = nenhuma, 2 = uso incorreto, 3 = ambígua.

## Regras
- DF-e: UF do IBGE, AAMM até `--ate`, DVs do CNPJ (ASCII-48, aceita alfanumérico), modelo, nNF > 0, DV mod 11.
- Boleto: moeda 9, três DVs mod 10, DV geral mod 11 (0, 10 e 11 viram 1), fator 0000 ou >= 1000.

## Aceite
- SC-001 a contagem é igual à força bruta em casos pequenos. SC-002 todo resultado passa num validador independente.
- SC-003 exemplos conhecidos de chave, CNPJ alfanumérico e boleto validam.

## Fora de escopo
- Emitente pessoa física (CPF): de propósito, para a ferramenta não reconstruir CPF mascarado.
- Boletos de arrecadação (48 dígitos, começam com 8). Existência do documento: DV correto não prova que ele existe.

## Pesquisa (GitHub, 2026-12-23)
Há validadores e geradores de chave. Nenhum resultado para recuperar dígitos ilegíveis; busca é indício, não prova.

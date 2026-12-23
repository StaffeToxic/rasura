# 002: contas de arrecadação e lote

## Contrato
- `rasura conta`: linha digitável de 48 posições (água, luz, tributos), 4 blocos de 11 + DV.
  O 3º dígito escolhe o cálculo de todos os DVs: 6 e 7 usam módulo 10; 8 e 9 usam módulo 11 (resto 0 ou 1 dá 0).
- Leitura `-`: uma leitura por linha na entrada padrão, uma resposta JSON por linha. Uma linha ruim vira
  `{"linha":N,"erro":"..."}` e não interrompe o lote. Saída 0 se todas forem únicas, senão 3.
- `--valor` em `conta` só faz sentido quando o 3º dígito é 6 ou 8 (valor efetivo).

## Aceite
- SC-001 contagem igual à força bruta nos dois módulos. SC-002 exemplo de DV do leiaute FEBRABAN (01230067896: 3 e 0).
- SC-003 lote com linha inválida no meio responde às demais.

## Fora de escopo (continua)
- Emitente CPF em chaves de DF-e, de propósito.

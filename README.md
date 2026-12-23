# rasura

Recupera dígitos ilegíveis da chave de acesso de NF-e (e CT-e, MDF-e, NFC-e) e da linha digitável de boletos.
Conta exatamente quantas leituras são possíveis, lista cada uma e diz qual dígito vale a pena reexaminar.
Rust puro, sem dependências, sem rede.

```
rasura nfe "5206 0433 0099 1100 2506 5501 2000 0007 8002 673? ??15"
rasura boleto "0019050095 4014481606? 0680935031? 3 ????0000000100" --vencimento 2007-12-31
rasura nfe "<chave lida errada>" --corrigir 2
```

`?` é um dígito ilegível e `[38]` é "3 ou 8". Rode `rasura --help` para as demais opções.

**Limites.** Dígito verificador correto não prova que o documento existe: confirme na SEFAZ ou no banco.
Não trata emitente CPF (de propósito) nem boletos de arrecadação. Build: `cargo build --release`.
As regras e a pesquisa de projetos parecidos estão em `specs/001-digit-recovery/spec.md`.

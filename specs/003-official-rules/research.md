# 003: conferência com fontes oficiais (2026-12-24)

| Regra | Fonte | Resultado |
|---|---|---|
| Chave: módulo 11, pesos 2 a 9, resto 0 ou 1 dá 0; leiautes com e sem tpEmis | [MOC NF-e, Visão Geral](https://moc.sped.fazenda.pr.gov.br/NFe_NFCe/VisaoGeral.html), 2.2.6 | confere |
| Letras só nas 12 primeiras posições do CNPJ, valor ASCII - 48 em toda a chave | [NT Conjunta 2025.001 v1.00](https://www.reformatributaria.com/wp-content/uploads/2025/05/CNPJ-alfanumerico.pdf) (cópia) | confere |
| Chave com letras é rejeitada antes da implantação (produção: 06/07/2026) | mesma nota | **faltava**, incluída |
| Boleto: DV geral módulo 11, dígito 1 para restos 0, 10 ou 1; fator 0000 = sem fator | [BCB, Carta-Circular 2.926](https://www.bcb.gov.br/pre/normativos/c_circ/2000/pdf/c_circ_2926_v1_O.pdf) | confere |
| Fator 9999 em 21/02/2025 e 1000 em 22/02/2025 | [Manual CNAB 400 do Sicredi](https://www.sicredi.com.br/media/produtos/filer_public/2026/03/12/manual_cnab_400_30.pdf), 10.7 | confere |
| Arrecadação: segmentos, identificador de valor 6 a 9, módulos 10 e 11 | [FEBRABAN, leiaute versão 8](https://cmsarquivos.febraban.org.br/Arquivos/documentos/PDF/Layout%20-%20C%C3%B3digo%20de%20Barras%20-%20Vers%C3%A3o%208%20-%2011_05_2026.pdf) | confere |

**UNVERIFIED:** o mês exato em que tpEmis entrou na chave (o código usa abril de 2011) e se versões posteriores
da NT mudaram a data do CNPJ alfanumérico.

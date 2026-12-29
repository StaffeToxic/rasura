# 004: página web

## Problema
Quem tem um boleto rasgado na mão não vai instalar Rust para recuperar três dígitos.

## Contrato
- Uma página estática cobre boleto, conta e chave de acesso, com as opções da linha de comando que ajudam uma pessoa:
  valor, vencimento, CNPJ, CNPJ com letras e erros de leitura (custo 2).
- O cálculo é o do crate, em WebAssembly. A lógica comum fica em `src/app.rs`; `src/wasm.rs` só troca texto com a página.
- Nada é enviado: a política de segurança da página só permite baixar arquivos do próprio site.
- O dígito recuperado aparece destacado, para conferência com o papel.

## Decisões
- **Interface escrita à mão, sem `wasm-bindgen`.** São três funções, e o crate continua sem dependências.
- **A data de hoje vem do navegador.** O módulo não tem relógio, e a chave de acesso não pode ter emissão futura.

## Aceite
- SC-001 resposta idêntica à da linha de comando nos casos de `web/test.mjs`.
- SC-002 uma leitura inválida mostra o motivo e não impede a seguinte. SC-003 a página funciona em tela de 375 px.

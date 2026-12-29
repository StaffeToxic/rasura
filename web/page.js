import { groups, load, progress, readPositions } from "./rasura.mjs";

const $ = (id) => document.getElementById(id);
const EXAMPLES = {
  nfe: ["5206 0433 0099 1100 2506 5501 2000 0007 8002 6730 16??", { cnpj: "33.009.911/0025-06" }],
  boleto: ["0019050095 4014481606? 0680935031? 3 ????0000000100", { vencimento: "2007-12-31" }],
  conta: ["836300000012 23450048?002 1809?5657313 00158963608?", {}],
};
const LABELS = {
  uf: "UF", emissao: "Emissão", cnpj: "CNPJ", modelo: "Modelo", serie: "Série", numero: "Número",
  banco: "Banco", valor: "Valor", vencimento: "Vencimento", segmento: "Segmento",
  codigo_de_barras: "Código de barras",
};
const form = $("form");
const result = $("result");
let run;

const kind = () => form.elements.kind.value;

function element(tag, text, className) {
  const node = document.createElement(tag);
  if (text !== undefined) node.textContent = text;
  if (className) node.className = className;
  return node;
}

function refresh() {
  for (const field of document.querySelectorAll("[data-for]")) {
    const active = field.dataset.for.split(" ").includes(kind());
    field.hidden = !active;
    for (const input of field.querySelectorAll("input")) input.disabled = !active;
  }
  const { read, expected } = progress(kind(), $("reading").value);
  $("count").textContent = `${read} de ${expected} posições`;
  $("count").classList.toggle("done", read === expected);
}

function clear() {
  result.replaceChildren();
}

function code(kindName, text, reading) {
  const line = element("p", undefined, "code");
  for (const [at, group] of groups(kindName, text)) {
    const span = element("span", undefined, "group");
    [...group].forEach((digit, i) => {
      // Marks what was recovered, so that it can be checked against the paper.
      span.append(reading[at + i] === digit ? digit : element("mark", digit));
    });
    line.append(span, " ");
  }
  return line;
}

function show(answer, kindName, reading) {
  clear();
  if (answer.erro) {
    result.append(element("h2", "Não deu para ler"), element("p", answer.erro));
    return;
  }
  const total = BigInt(answer.total);
  const count = total.toLocaleString("pt-BR");
  const title = total === 0n ? "Nenhuma leitura possível"
    : total === 1n ? "Só uma leitura é possível"
    : total === 2n ** 128n - 1n ? `Pelo menos ${count} leituras possíveis`
    : `${count} leituras possíveis`;
  result.append(element("h2", title));
  if (total === 0n) {
    result.append(element("p", "Algum dígito lido deve estar errado. Troque os duvidosos por ? ou permita erros de leitura."));
    return;
  }
  if (answer.custo > 0) {
    result.append(element("p", "Os dígitos lidos não fecham. Estas são as leituras com menos trocas."));
  }
  if (answer.reexaminar) {
    const hint = element("p", undefined, "hint");
    hint.append("Olhe de novo a ", element("strong", `posição ${answer.reexaminar}`), ": é a que mais reduz as possibilidades.");
    result.append(hint);
  }
  const list = element("ol");
  for (const item of answer.respostas) {
    const entry = element("li");
    entry.append(code(kindName, item.codigo, reading));
    const details = Object.entries(item).filter(([key]) => key !== "codigo");
    if (details.length) {
      const facts = element("dl");
      for (const [key, value] of details) {
        const pair = element("div");
        pair.append(element("dt", LABELS[key] ?? key), element("dd", key === "valor" ? `R$ ${value.replace(".", ",")}` : value));
        facts.append(pair);
      }
      entry.append(facts);
    }
    const copy = element("button", "Copiar", "copy");
    copy.type = "button";
    copy.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(item.codigo);
        copy.textContent = "Copiado";
      } catch {
        copy.textContent = "Selecione e copie";
      }
    });
    entry.append(copy);
    list.append(entry);
  }
  result.append(list);
  if (total > BigInt(answer.respostas.length)) {
    result.append(element("p", `Mostrando as primeiras ${answer.respostas.length}. Preencha o que mais souber do documento.`));
  }
  result.append(element("p", "Os dígitos verificadores conferem, mas isso não prova que o documento existe. Confirme na SEFAZ ou no banco antes de usar ou pagar.", "warning"));
}

form.addEventListener("input", refresh);
form.addEventListener("change", (event) => {
  if (event.target.name === "kind") clear();
});
form.addEventListener("submit", (event) => {
  event.preventDefault();
  const reading = $("reading").value;
  const args = [kind(), reading];
  for (const input of form.querySelectorAll("[data-option]:not(:disabled)")) {
    if (input.type === "checkbox" ? input.checked : input.value.trim()) {
      args.push(input.dataset.option);
      if (input.type !== "checkbox") args.push(input.value.trim());
      else if (input.dataset.value) args.push(input.dataset.value);
    }
  }
  show(run(args), kind(), readPositions(reading));
  result.scrollIntoView({ block: "nearest" });
});
$("example").addEventListener("click", () => {
  const [reading, options] = EXAMPLES[kind()];
  for (const input of form.querySelectorAll("[data-option]")) {
    if (input.type === "checkbox") input.checked = false;
    else input.value = options[input.dataset.option.slice(2)] ?? "";
  }
  $("reading").value = reading;
  refresh();
  form.requestSubmit();
});

refresh();
try {
  run = await load(fetch("rasura.wasm").then((r) => {
    if (!r.ok) throw new Error(r.status);
    return r.arrayBuffer();
  }));
  $("submit").disabled = $("example").disabled = false;
} catch {
  show({ erro: "O programa não carregou. Verifique a conexão e recarregue a página." });
}

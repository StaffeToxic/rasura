// The page must give the same answer as the command line. Run after web/build.sh and cargo build --release.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { groups, load, progress, readPositions } from "./rasura.mjs";

const root = new URL("../", import.meta.url);
const run = await load(readFile(new URL("_site/rasura.wasm", root)));
const cli = fileURLToPath(new URL(`target/release/rasura${process.platform === "win32" ? ".exe" : ""}`, root));
const native = (args) => spawnSync(cli, [...args, "--json"], { encoding: "utf8" });

const cases = [
  ["nfe", "5206043300991100250655012000000780026730161?"],
  ["nfe", "520604330099110025065501200000078002673????5"],
  ["nfe", "52060433009911002506550120000007800267301616"],
  ["nfe", "52060433009911002506550120000007800267301616", "--corrigir", "2"],
  ["nfe", "2607??????????????????????????????????????????".slice(0, 44), "--alfanumerico"],
  ["boleto", "0019050095 4014481606? 0680935031? 3 ????0000000100", "--vencimento", "2007-12-31"],
  ["boleto", "?".repeat(47)],
  ["conta", `8???0000001${"?".repeat(37)}`, "--valor", "123,45"],
];
for (const args of cases) {
  test(`same answer as the command line: ${args.join(" ")}`, () => {
    const out = native(args);
    assert.notEqual(out.stdout, "", out.stderr);
    assert.deepEqual(run(args), JSON.parse(out.stdout));
  });
}

test("a bad reading gives a message and the next request still works", () => {
  assert.match(run(["nfe", 'ab"c']).erro, /caractere inesperado/);
  assert.match(run(["boleto", "123"]).erro, /3 posições/);
  assert.match(run(["outro", "1"]).erro, /comando desconhecido/);
  assert.equal(run(cases[0]).total, "1");
});

test("a reading pasted in several lines is one argument", () => {
  assert.equal(run(["nfe", "520604330099110025065501\n2000000780026730161?"]).total, "1");
});

test("the issue date limit follows the given clock", () => {
  const key = ["nfe", "5206043300991100250655012000000780026730161?"];
  assert.equal(run(key, Date.UTC(2006, 2, 1)).total, "0");
  assert.equal(run(key, Date.UTC(2006, 4, 1)).total, "1");
});

test("positions and printed groups", () => {
  assert.deepEqual(readPositions("1.? [38]-a"), ["1", null, null, "A"]);
  assert.deepEqual(progress("boleto", "12 [38]?"), { read: 4, expected: 47 });
  for (const [kind, size] of [["nfe", 44], ["boleto", 47], ["conta", 48]]) {
    const code = "1".repeat(size);
    assert.equal(groups(kind, code).map(([, g]) => g).join(""), code);
  }
});

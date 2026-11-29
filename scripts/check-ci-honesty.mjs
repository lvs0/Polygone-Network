#!/usr/bin/env node
// check-ci-honesty.mjs — CI.1 : la matrice ne promet pas ce qu'elle ne peut pas prouver.
//
// Vérifie trois choses, par lecture du texte (aucune dépendance) :
//
//   1. Les jobs Windows sont soit le canari workspace non bloquant, soit le job
//      `windows-lite` bloquant mais strictement limité à CLI/gateway/node.
//   2. Le job bloquant `test` reste Linux/macOS : le portage complet n'est pas
//      présenté comme supporté.
//   3. La fabrique Windows existe réellement : `compile_error!` n'est plus la
//      raison d'exclure Windows de la matrice complète.
//
// Ce script ne lance pas GitHub Actions et ne prétend pas le faire : il vérifie
// la structure du workflow. Le run distant reste la preuve de bout en bout.
//
// Sortie 0 si la matrice est honnête, 1 sinon, avec le job fautif nommé.

import { readFileSync, existsSync } from "node:fs";
import { join, dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const workflowPath = join(ROOT, ".github/workflows/ci.yml");
const resourcesPath = join(ROOT, "daemon/src/resources/mod.rs");
const windowsPath = join(ROOT, "daemon/src/resources/windows.rs");
const failures = [];

if (!existsSync(workflowPath)) {
  console.error("CI : .github/workflows/ci.yml introuvable");
  process.exit(1);
}

const workflow = readFileSync(workflowPath, "utf8");
const lines = workflow.split("\n");

const jobs = [];
let current = null;
for (const line of lines) {
  const start = line.match(/^ {2}([A-Za-z0-9_-]+):\s*$/);
  if (start) {
    current = { name: start[1], lines: [] };
    jobs.push(current);
    continue;
  }
  if (current) current.lines.push(line);
}

const isWindows = (job) => job.lines.some((line) => /windows-latest|windows-\d/.test(line));
const allowsFailure = (job) =>
  job.lines.some((line) => /^\s*continue-on-error:\s*true\s*$/.test(line));

if (jobs.length === 0) {
  failures.push("aucun job lisible : le format du workflow a changé");
}

for (const job of jobs) {
  if (!isWindows(job)) continue;
  const body = job.lines.join("\n");
  if (job.name === "test") {
    failures.push("job « test » bloquant cible Windows : la matrice complète n'est pas supportée");
    continue;
  }

  if (job.name === "windows-lite") {
    if (allowsFailure(job)) {
      failures.push("job « windows-lite » est autorisé à échouer : Windows lite doit être bloquant");
    }
    for (const needle of ["cargo build", "-p polygone-client", "-p polygone-gateway"]) {
      if (!body.includes(needle)) {
        failures.push(`job « windows-lite » ne contient pas « ${needle} »`);
      }
    }
    if (/--workspace|-p polygoned|-p polygone-petals|-p polygone-relay|-p polygone-tui/.test(body)) {
      failures.push("job « windows-lite » dépasse le périmètre CLI/gateway/node");
    }
    continue;
  }

  if (/canary|canari/i.test(job.name) || /canari|non bloquant/i.test(body)) {
    if (!allowsFailure(job)) {
      failures.push("canari Windows sans continue-on-error: true : le portage complet reste expérimental");
    }
    if (!/cargo build --workspace/.test(body)) {
      failures.push("canari Windows ne teste pas l'espace de travail complet : il ne prouve plus rien");
    }
    continue;
  }

  failures.push(`job « ${job.name} » cible Windows sans déclaration de périmètre (lite ou canari)`);
}

const blocking = jobs.find((job) => job.name === "test");
if (!blocking) {
  failures.push("job bloquant « test » absent : le contrôle ne sait plus quoi vérifier");
} else if (!/ubuntu-latest/.test(blocking.lines.join("\n"))) {
  failures.push("job « test » ne cible plus Linux : la matrice a perdu sa base");
}

const resources = existsSync(resourcesPath) ? readFileSync(resourcesPath, "utf8") : "";
if (!/#\[cfg\(target_os = "windows"\)\]\s*pub fn create_platform/.test(resources)) {
  failures.push("daemon/src/resources/mod.rs n'a pas de fabrique Windows bloquante");
}
if (!existsSync(windowsPath)) {
  failures.push("daemon/src/resources/windows.rs absent : l'édition Windows lite n'a pas d'implémentation");
} else if (!/impl Platform for WindowsPlatform/.test(readFileSync(windowsPath, "utf8"))) {
  failures.push("WindowsPlatform n'implémente pas Platform : la fabrique Windows est une coquille vide");
}

if (!workflow.includes("check-ci-honesty.mjs")) {
  failures.push("le workflow ne lance pas ce contrôle : la porte ne se referme pas d'elle-même");
}

if (failures.length) {
  console.error(`${failures.length} écart(s) dans la matrice CI :`);
  for (const message of failures) console.error(`  - ${message}`);
  process.exit(1);
}

console.log(
  `matrice honnête : ${jobs.length} jobs, Windows lite bloquant et portage complet non bloquant`,
);

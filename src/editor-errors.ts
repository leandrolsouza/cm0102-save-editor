import { clubFieldLabel } from "./club-translation";
import { diagnosticMessages, diagnosticTemplates } from "./diagnostic-messages";
import { boundText, resolveCopy } from "./profile-copy";
import { profileMessages } from "./profile-messages";

const placeholders = /\{(\w+)\}/g;
const escapeRegex = (text: string) => text.replace(/[.*+?^$()|[\]{}\\]/g, "\\$&");

const templates = diagnosticTemplates.map(([portuguese, english]) => {
  const parts: string[] = [];
  const parameters: string[] = [];
  let end = 0;
  for (const placeholder of portuguese.matchAll(placeholders)) {
    parts.push(escapeRegex(portuguese.slice(end, placeholder.index)), "(.*?)");
    parameters.push(placeholder[1]);
    end = placeholder.index + placeholder[0].length;
  }
  parts.push(escapeRegex(portuguese.slice(end)));
  return { pattern: new RegExp("^" + parts.join("") + "$", "s"), english, portuguese, parameters };
});

const fields = new Map<string, string>();
for (const [key, [portuguese, english]] of Object.entries(profileMessages)) {
  if (key.startsWith("attribute_")) fields.set(portuguese, english);
}
for (const [portuguese, english] of [
  ["O primeiro nome", "The first name"], ["O sobrenome", "The surname"], ["O nome comum", "The common name"],
  ["um primeiro nome", "a first name"], ["um sobrenome", "a surname"], ["um nome comum", "a common name"],
  ["nacionalidade primária", "primary nationality"], ["nacionalidade secundária", "secondary nationality"],
  ["Condição física", "Condition"], ["Ritmo de jogo", "Match fitness"],
  ["Número da camisa", "Shirt number"], ["Disponibilidade", "Availability"],
]) fields.set(portuguese, english);

const windowsErrors: Readonly<Record<number, readonly [string, string]>> = {
  2: ["Arquivo não encontrado", "File not found"],
  3: ["Caminho não encontrado", "Path not found"],
  5: ["Acesso negado", "Access denied"],
  32: ["Arquivo em uso por outro processo", "File in use by another process"],
  33: ["Arquivo bloqueado por outro processo", "File locked by another process"],
  80: ["O arquivo já existe", "File already exists"],
  112: ["Espaço em disco insuficiente", "Insufficient disk space"],
  183: ["O arquivo ou diretório já existe", "File or directory already exists"],
};

function externalReason(reason: string): string {
  const code = /\((?:os error|código do sistema) (\d+)\)/i.exec(reason)?.[1];
  if (!code) return boundText("Erro do sistema", "System error");
  const labels = windowsErrors[Number(code)];
  if (labels) return boundText(labels[0] + " · " + code, labels[1] + " · " + code);
  return boundText("Código do sistema " + code, "System error code " + code);
}

function englishArgument(template: string, name: string, value: string): string {
  if (name === "error") return externalReason(value);
  if (name === "label" || template.startsWith("{arg1} deve") || template.startsWith("{arg1} não alcança")
      || template.startsWith("Escolha {arg1}") || template.startsWith("Escolha uma {arg1}")) {
    return fields.get(value) ?? value;
  }
  if (template.startsWith("O crédito deixa")) return clubFieldLabel(value);
  return value;
}

function errorMessage(error: unknown): string {
  if (typeof error === "object" && error !== null) {
    if ("message" in error && typeof error.message === "string") return error.message;
    if ("detail" in error && typeof error.detail === "string") return error.detail;
  }
  return String(error);
}

export function translatedDiagnostic(error: unknown): string | null {
  const message = errorMessage(error);
  if (resolveCopy(message) !== message) return message;
  if (Object.hasOwn(diagnosticMessages, message)) return boundText(message, diagnosticMessages[message]);
  for (const { pattern, english, portuguese, parameters } of templates) {
    const match = pattern.exec(message);
    if (!match) continue;
    const values = Object.fromEntries(parameters.map((parameter, index) => [parameter, match[index + 1]]));
    const render = (template: string, translate: boolean) => template.replace(placeholders, (_, name: string) =>
      name === "error" || translate ? englishArgument(portuguese, name, values[name]) : values[name]);
    return boundText(render(portuguese, false), render(english, true));
  }
  return null;
}

export function editorError(error: unknown): string {
  return translatedDiagnostic(error) ?? boundText(
    "Não foi possível concluir a operação. Confira os dados e tente novamente.",
    "The editor could not complete this operation. Check the data and try again.",
  );
}

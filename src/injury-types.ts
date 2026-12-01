// injury.dat stores the type as a zero-based index.
import { locale } from "./i18n";
import { copy, resolveCopy } from "./profile-copy";
import { profileMessages } from "./profile-messages";

type InjuryCopyKey = Extract<keyof typeof profileMessages, `injuryType${number}`>;

export function injuryName(kind: number): string {
  const key = `injuryType${kind}`;
  return Object.hasOwn(profileMessages, key) ? copy(key as InjuryCopyKey) : copy("injuryTypeCode", kind);
}

export function injuryOptions() {
  return Array.from({ length: 77 }, (_, value) => ({ label: injuryName(value), value }))
    .sort((first, second) => resolveCopy(first.label).localeCompare(resolveCopy(second.label), locale));
}

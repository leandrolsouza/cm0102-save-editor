import { copy } from "./profile-copy";
import { profileMessages } from "./profile-messages";

type AttributeCopyKey = Extract<keyof typeof profileMessages, `attribute_${string}`>;
type AttributeGroupCopyKey = Extract<keyof typeof profileMessages, `attributeGroup_${string}`>;

export function attributeLabel(key: string): string {
  if (key === "ca") return copy("currentAbilityCa");
  if (key === "pa") return copy("potentialAbilityPa");
  const message = `attribute_${key}`;
  return Object.hasOwn(profileMessages, message) ? copy(message as AttributeCopyKey) : key;
}

export function attributeGroupLabel(group: string): string {
  const message = `attributeGroup_${group}`;
  return Object.hasOwn(profileMessages, message) ? copy(message as AttributeGroupCopyKey) : group;
}

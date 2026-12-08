import { boundText, copy } from "./profile-copy";

const roles = {
  goalkeeper: ["positionGoalkeeper", "GR", "GK", "goalkeeper"],
  sweeper: ["positionSweeper", "L", "SW", "defence"],
  defender: ["positionDefender", "D", "D", "defence"],
  defensiveMidfielder: ["positionDefensiveMidfielder", "MD", "DM", "midfield"],
  midfielder: ["positionMidfielder", "M", "M", "midfield"],
  attackingMidfielder: ["positionAttackingMidfielder", "MO", "AM", "midfield"],
  forward: ["positionForward", "AV", "F", "attack"],
  striker: ["positionStriker", "PL", "ST", "attack"],
} as const;

const sides = {
  right: ["positionRight", "D", "R"],
  left: ["positionLeft", "E", "L"],
  centre: ["positionCentre", "C", "C"],
} as const;

const ratingRoles = {
  goalkeeper: roles.goalkeeper,
  sweeper: roles.sweeper,
  defender: roles.defender,
  defensive_midfielder: roles.defensiveMidfielder,
  midfielder: roles.midfielder,
  attacking_midfielder: roles.attackingMidfielder,
  attacker: roles.forward,
  wing_back: ["attribute_wing_back", "AL", "WB", "defence"],
} as const;

const ratingSides = { right_side: sides.right, left_side: sides.left, central: sides.centre } as const;

export type PlayerRole = keyof typeof roles;
export type PlayerSide = keyof typeof sides;
export type PlayerPosition = { roles: PlayerRole[]; sides: PlayerSide[] };
export type PositionRating<Key extends string> = [key: Key, rating: number];
export type PlayerPositionFit = {
  position: PositionRating<keyof typeof ratingRoles>;
  sides: PositionRating<keyof typeof ratingSides>[];
};

export const playerRoles = Object.keys(roles) as PlayerRole[];
export const playerSides = Object.keys(sides) as PlayerSide[];

export function playerRoleLabel(role: PlayerRole): string {
  return copy(roles[role][0]);
}

export function playerSideLabel(side: PlayerSide): string {
  return copy(sides[side][0]);
}

function playerPositionLabel(position: PlayerPosition): string {
  const roleText = position.roles.map(playerRoleLabel).join("/");
  const sideText = position.sides.map(playerSideLabel).join("/");
  return sideText ? `${roleText} (${sideText})` : roleText;
}

export function playerPositionBadge(
  position: PlayerPosition,
  escape: (value: string) => string,
  description = playerPositionLabel(position),
): string {
  const roleBadges = position.roles.map((role) => roleSegment(roles[role], escape)).join("");
  const sideText = position.sides.map((side) => {
    const [, portuguese, english] = sides[side];
    return boundText(portuguese, english);
  }).join("/");
  return positionBadgeMarkup(roleBadges, sideText ? [sideText] : [], description, escape);
}

export function playerPositionFitBadge(
  { position: [role, rating], sides: qualifyingSides }: PlayerPositionFit,
  escape: (value: string) => string,
  format: (value: number) => string,
): string {
  const roleDisplay = ratingRoles[role];
  const score = (value: number) => ` ${format(value)}/20`;
  const sideLabels = qualifyingSides.map(([side, value]) => {
    const [, portuguese, english] = ratingSides[side];
    return boundText(portuguese, english) + score(value);
  });
  const description = [
    copy(roleDisplay[0]) + score(rating),
    ...qualifyingSides.map(([side, value]) => copy(ratingSides[side][0]) + score(value)),
  ].join(" · ");
  return positionBadgeMarkup(roleSegment(roleDisplay, escape, score(rating)), sideLabels, description, escape);
}

function roleSegment(
  [, portuguese, english, line]: readonly [string, string, string, string],
  escape: (value: string) => string,
  suffix = "",
): string {
  return `<span class="player-position-role" data-position-line="${line}">${escape(boundText(portuguese, english) + suffix)}</span>`;
}

function positionBadgeMarkup(
  roleMarkup: string,
  sideLabels: string[],
  description: string,
  escape: (value: string) => string,
): string {
  const label = escape(description);
  const sideMarkup = sideLabels.map((side) => `<span class="player-position-sides">${escape(side)}</span>`).join("");
  return `<span class="player-position-badge" title="${label}" aria-hidden="true">${roleMarkup}${sideMarkup}</span><span class="sr-only">${label}</span>`;
}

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

export type PlayerRole = keyof typeof roles;
export type PlayerSide = keyof typeof sides;
export type PlayerPosition = { roles: PlayerRole[]; sides: PlayerSide[] };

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
  const label = escape(description);
  const roleBadges = position.roles.map((role) => {
    const [, portuguese, english, line] = roles[role];
    return `<span class="player-position-role" data-position-line="${line}">${escape(boundText(portuguese, english))}</span>`;
  }).join("");
  const sideText = position.sides.map((side) => {
    const [, portuguese, english] = sides[side];
    return boundText(portuguese, english);
  }).join("/");
  return `<span class="player-position-badge" title="${label}" aria-hidden="true">${roleBadges}${
    sideText ? `<span class="player-position-sides">${escape(sideText)}</span>` : ""
  }</span><span class="sr-only">${label}</span>`;
}

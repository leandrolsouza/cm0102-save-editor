type Result = { id: number; points: number; goals_for: number; goals_against: number; won: number };

function compare(a: Result, b: Result, keys: number[]): number {
  if (a.points !== b.points) return a.points - b.points;
  for (const key of keys) {
    let delta: number;
    switch (key) {
      case 1: delta = (a.goals_for - a.goals_against) - (b.goals_for - b.goals_against); break;
      case 2: delta = a.goals_for - b.goals_for; break;
      case 3: delta = a.won - b.won; break;
      default: return 0;
    }
    if (delta) return delta;
  }
  return 0;
}

// A tie after all verified criteria leaves a range, even if CM stores a unique position.
function rankBounds(table: Result[], row: Result, keys: number[]) {
  let first = 1;
  let tied = 0;
  for (const opponent of table) {
    if (opponent.id === row.id) continue;
    const delta = compare(opponent, row, keys);
    if (delta > 0) first++;
    if (delta === 0) tied++;
  }
  return { first, last: first + tied };
}

function rankLabel(first: number, last: number): string {
  return first === last ? String(first) : `${first}–${last}`;
}

export function projectedRank(table: Result[], row: Result, keys: number[]): string {
  const { first, last } = rankBounds(table, row, keys);
  return rankLabel(first, last);
}

export function rankingOrders(keys: number[]): number[][] {
  if (keys.length < 2) return [keys];
  return keys.flatMap(key => rankingOrders(keys.filter(other => other !== key)).map(rest => [key, ...rest]));
}

type ImpactStanding = Result & { name: string; saved_points: number };
export type LeagueImpact = {
  name: string; standings: ImpactStanding[]; ranking: [number[], number[]];
  promotion: [number, number] | null; playoffs: number | null; relegation: [number, number] | null;
};
type Zone = "promotion" | "playoff" | "relegation" | "other";

function zone(league: LeagueImpact, rank: number, step: 0 | 1): Zone {
  const direct = league.promotion?.[step] ?? 0;
  if (rank <= direct) return "promotion";
  if (rank <= direct + (league.playoffs ?? 0)) return "playoff";
  if (rank > league.standings.length - (league.relegation?.[step] ?? 0)) return "relegation";
  return "other";
}

export function leagueEffects(league: LeagueImpact) {
  const saved = league.standings.map(row => ({ ...row, points: row.saved_points }));
  const forecast = (index: number, step: 0 | 1) => {
    const table = step === 0 ? saved : league.standings;
    const row = table[index];
    const { first, last } = rankBounds(table, row, league.ranking[step]);
    const zones = new Set<Zone>();
    for (let rank = first; rank <= last; rank++) zones.add(zone(league, rank, step));
    return { points: row.points, rank: rankLabel(first, last), zones: [...zones], first };
  };
  return league.standings.map((row, index) => {
    const before = forecast(index, 0);
    const after = forecast(index, 1);
    const changed = before.points !== after.points || before.rank !== after.rank ||
      before.zones.join() !== after.zones.join();
    return { name: row.name, before, after, changed };
  }).sort((a, b) => a.after.first - b.after.first);
}

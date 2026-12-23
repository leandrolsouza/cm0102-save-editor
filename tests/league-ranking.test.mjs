import assert from "node:assert/strict";
import test from "node:test";
import { leagueEffects, projectedRank, rankingOrders } from "../src/league-ranking.ts";

const a = { id: 1, goals_for: 6, goals_against: 2, won: 2, points: 9 };
const b = { id: 2, goals_for: 7, goals_against: 5, won: 3, points: 9 };
const c = { id: 3, goals_for: 6, goals_against: 2, won: 3, points: 9 };
const d = { id: 4, goals_for: 10, goals_against: 12, won: 4, points: 12 };
const table = [a, b, c, d];

test("ties use only the known prefix and leave unresolved places as ranges", () => {
  assert.equal(projectedRank(table, a, []), "2–4");
  assert.equal(projectedRank(table, a, [1, 2]), "2–3");
  assert.equal(projectedRank(table, a, [1, 2, 3]), "3");
  assert.equal(projectedRank(table, a, [1, 4, 3]), "2–3");
  assert.equal(projectedRank(table, b, [2, 1]), "2");
  assert.equal(projectedRank(table, b, [1, 2]), "4");
  assert.equal(projectedRank(table, b, [3, 1, 2]), "3");
});

test("a proposed deduction replaces the selected result without mutating the table", () => {
  assert.equal(projectedRank(table, { ...d, points: 9 }, [1, 2]), "4");
  assert.equal(projectedRank(table, { ...d, points: 9 }, [3, 1, 2]), "1");
  assert.equal(projectedRank(table, { ...d, points: -1 }, [3, 1, 2]), "4");
  assert.equal(d.points, 12);
  assert.deepEqual(rankingOrders([2, 1]), [[2, 1], [1, 2]]);
  assert.equal(new Set(rankingOrders([3, 1, 2]).map(String)).size, 6);
});

test("review combines the original points, all deductions and both ranking orders", () => {
  const league = {
    name: "League", promotion: null, playoffs: null, relegation: [1, 2],
    ranking: [[1, 2, 3], [3, 1, 2]],
    standings: table.map(row => ({
      ...row, name: String(row.id), saved_points: row.points, points: row.id === 4 ? 9 : row.id === 3 ? 8 : row.points,
    })),
  };
  const effects = leagueEffects(league);
  assert.deepEqual(effects.map(row => row.name), ["4", "2", "1", "3"]);
  assert.equal(effects[0].before.points, 12);
  assert.equal(effects[0].after.points, 9);
  assert.equal(effects[1].before.rank, "4");
  assert.equal(effects[1].after.rank, "2");
  assert.deepEqual(effects[1].before.zones, ["relegation"]);
  assert.deepEqual(effects[1].after.zones, ["other"]);
  assert.equal(effects.every(row => row.changed), true);
  assert.equal(league.standings[3].saved_points, 12);
});

test("review keeps every possible outcome for ties crossing a cutoff", () => {
  const league = {
    name: "League", promotion: [1, 2], playoffs: 1, relegation: null,
    ranking: [[], []], standings: table.map(row => ({ ...row, name: String(row.id), saved_points: row.points })),
  };
  const effects = leagueEffects(league);
  assert.equal(effects[0].changed, false);
  assert.equal(effects[1].before.rank, "2–4");
  assert.equal(effects[1].after.rank, "2–4");
  assert.deepEqual(effects[1].before.zones, ["playoff", "other"]);
  assert.deepEqual(effects[1].after.zones, ["promotion", "playoff", "other"]);
  assert.equal(effects[1].changed, true);
});

test("CM 3.9.68 orders a three-way tie by wins, then goal difference before goals scored", () => {
  // English Premier Division, 7 February 2002. Ranks are relative to the tied clubs.
  const tied = [
    { id: 1, name: "Chelsea", won: 12, goals_for: 35, goals_against: 23 },
    { id: 2, name: "Fulham", won: 13, goals_for: 48, goals_against: 46 },
    { id: 3, name: "Leeds United", won: 13, goals_for: 39, goals_against: 32 },
  ].map(row => ({ ...row, points: 43, saved_points: 43 }));
  const effects = leagueEffects({
    name: "Premier Division", standings: tied, ranking: [[1, 2, 3], [3, 1, 2]],
    promotion: null, playoffs: null, relegation: null,
  });
  assert.deepEqual(effects.map(row => [row.name, row.before.rank, row.after.rank]), [
    ["Leeds United", "2", "1"],
    ["Fulham", "3", "2"],
    ["Chelsea", "1", "3"],
  ]);
});

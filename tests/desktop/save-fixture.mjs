// Minimal uncompressed save using the container and record layouts in docs/save-format.md.
function playerBlocks(clubId = 88) {
  const club = Buffer.alloc(581);
  club.writeInt32LE(clubId);
  club.write("Test Club", 4);

  const staff = Buffer.alloc(110);
  staff.writeInt32LE(-1, 8); // No surname.
  staff.writeInt32LE(-1, 12); // No common name.
  staff.writeInt32LE(clubId, 57); // Club ID.
  staff.writeInt32LE(121, 97); // Player record ID.

  const player = Buffer.alloc(70);
  player.writeInt32LE(121);
  player.writeInt16LE(144, 5); // CA.
  player.writeInt16LE(180, 7); // PA.

  const name = Buffer.alloc(60);
  name.write("Test Player");
  return [
    ["club.dat", club],
    ["staff.dat", staff],
    ["player.dat", player],
    ["first_names.dat", name],
    ["second_names.dat", Buffer.alloc(0)],
    ["common_names.dat", Buffer.alloc(0)],
    ["Opaque.dat", Buffer.from("preserve all bytes")],
  ];
}

function container(blocks) {
  const header = Buffer.alloc(12 + 268 * blocks.length);
  header.writeInt32LE(3);
  header.writeInt32LE(blocks.length, 8);
  let offset = header.length;
  for (const [index, [blockName, contents]] of blocks.entries()) {
    const entry = 12 + index * 268;
    header.writeInt32LE(offset, entry);
    header.writeInt32LE(contents.length, entry + 4);
    header.write(blockName, entry + 8);
    offset += contents.length;
  }
  return Buffer.concat([header, ...blocks.map(([, contents]) => contents)]);
}

export function playerSave() {
  return container(playerBlocks());
}

export function adultPlayerSave() {
  const blocks = playerBlocks();
  const staff = blocks[1][1];
  const player = blocks[2][1];
  staff.writeInt32LE((1979 << 16) | 194, 16); // Birthday, 22 years before the career date.
  player[21] = 20; // Striker aptitude.
  const general = Buffer.alloc(3952);
  general.write("3.9.68", 2004);
  general.writeInt32LE((2001 << 16) | 194, 3944);
  return container([...blocks, ["general.dat", general]]);
}

export function scheduledTransferSave(managed = false, activePayments = false) {
  const blocks = new Map(playerBlocks(0));
  const origin = blocks.get("club.dat");
  const destination = Buffer.alloc(581);
  origin.write("Origin FC\0", 4);
  destination.writeInt32LE(1);
  destination.write("Destination FC", 4);
  if (managed) destination.writeInt32LE(1, 207);
  for (const club of [origin, destination]) club.fill(0xff, 215, 415);
  origin.writeInt32LE(0, 215); // The player starts in the origin squad.
  blocks.set("club.dat", Buffer.concat([origin, destination]));
  blocks.set("nat_club.dat", Buffer.alloc(0));
  blocks.get("player.dat").writeInt32LE(0); // Match the indexed staff and player IDs.
  blocks.get("staff.dat").writeInt32LE(0, 97);
  if (managed) {
    const staff = Buffer.alloc(17 * 110);
    blocks.get("staff.dat").copy(staff);
    staff.writeInt32LE(6_250_000, 82);
    for (let i = 1; i <= 16; i++) {
      const row = staff.subarray(i * 110);
      row.writeInt32LE(i);
      for (const offset of [8, 12, 97]) row.writeInt32LE(-1, offset);
      row.writeInt32LE(i === 1 ? 1 : -1, 57);
    }
    staff[110 + 61] = 5;
    blocks.set("staff.dat", staff);
    blocks.set("human_manager.dat", Buffer.alloc(0));
  }

  const count = managed ? 17 : 1;
  const general = Buffer.alloc(4007 + 79 * count);
  general.write("26/27 V1.1", 2004);
  general.writeInt32LE((2027 << 16) | 37, 3944); // 7 February 2027.
  general.writeInt32LE(count, 4003);
  for (let i = 0; i < count; i++) {
    general.writeInt32LE(i, 4007 + 79 * i);
    general.writeInt32LE(-1, 4011 + 79 * i); // No temporary contract.
  }
  blocks.set("general.dat", general);

  const contracts = Buffer.alloc(8 + 80 + 13);
  contracts.writeInt32LE(1, 4); // One active contract, followed by empty offer catalogues.
  const current = contracts.subarray(8, 88);
  current.writeInt32LE(5_000, 12);
  current.writeInt32LE((2026 << 16) | 181, 37); // 1 July 2026.
  current.writeInt32LE((2027 << 16) | 364, 45); // 31 December 2027.
  current[53] = 2; // Fixed-term, full-time contract.
  current.writeInt32LE(-1, 74);
  contracts[contracts.length - 1] = 1;
  blocks.set("contract.dat", contracts);

  // Empty offers and history tables, one staff flag row and two club info rows.
  const flags = 16 + 300 + 10 + 72 + 18 + 12;
  const tables = flags + 8 * count + 2;
  const transfer = Buffer.alloc(tables + 12 + (activePayments ? 39 : 0) + 32 + 8);
  if (activePayments) {
    current.writeInt16LE(14, 59);
    blocks.get("staff.dat")[34] = 237;
    transfer[flags] = 0x0e;
    transfer[flags + 7] = 235;
    transfer.writeInt32LE(1, tables);
    transfer[tables + 4] = 50;
    transfer.writeInt32LE(1, tables + 9);
    const league = tables + 4 + 13;
    transfer.writeInt32LE(1, league);
    transfer.writeInt32LE(4_200_000, league + 8);
    transfer[league + 12] = 5;
    transfer.writeInt32LE(1, league + 13);
    const caps = league + 4 + 13;
    transfer.writeInt32LE(1, caps);
    transfer.writeInt32LE(1000, caps + 8);
    transfer[caps + 12] = 10;
    transfer.writeInt32LE(1, caps + 13);
  }
  blocks.set("transfer.dat", transfer);
  return container([...blocks]);
}

export function transferBudgetSave({ balance, adjustment = 0, clubReputation = 0, divisionReputation = 0, version = "3.9.68" }) {
  const blocks = playerBlocks(0);
  const club = blocks[0][1];
  // Unknown nation, no stadium, no chairman, no manager and no continental competition.
  for (const offset of [83, 105, 191, 207, 475]) club.writeInt32LE(-1, offset);
  club.writeInt16LE(clubReputation, 128);

  const division = Buffer.alloc(107);
  division.write("Test League", 4);
  division.writeInt16LE(divisionReputation, 105);
  const finance = Buffer.alloc(359);
  finance.writeBigInt64LE(BigInt(balance));
  const board = Buffer.alloc(4 + 73 + 5 * 4);
  board.writeInt32LE(1); // One club board record.
  board.writeInt32LE(adjustment, 4 + 40);
  const general = Buffer.alloc(2024);
  general.write(version, 2004);

  return container([...blocks,
    ["nat_club.dat", Buffer.alloc(0)],
    ["club_comp.dat", division],
    ["Test League_0.tmp", Buffer.alloc(0)],
    ["finance.dat", finance],
    ["man_conf.dat", board],
    ["general.dat", general],
    ["nonplayer.dat", Buffer.alloc(0)],
  ]);
}

export function managedSquadSave() {
  const blocks = new Map(playerBlocks(0));
  const club = blocks.get("club.dat");
  club.writeInt32LE(2, 207);
  club.fill(255, 215, 415);
  const staff = Buffer.alloc(18 * 110); // Two players and the final 16 human manager slots.
  for (let i = 0; i < 18; i++) {
    const row = staff.subarray(i * 110);
    row.writeInt32LE(i);
    row.writeInt32LE(i, 4);
    for (const field of [8, 12, 97]) row.writeInt32LE(-1, field);
    row.writeInt32LE(i <= 2 ? 0 : -1, 57);
  }
  staff[2 * 110 + 61] = 5;
  const names = Buffer.alloc(180);
  names.write("Manager", 120);
  const players = Buffer.alloc(140);
  for (const [id, name, age, ca] of [[0, "Senior Keeper", 34, 144], [1, "Junior Keeper", 21, 110]]) {
    names.write(name, id * 60);
    club.writeInt32LE(id, 215 + id * 4);
    staff.writeInt32LE(id, id * 110 + 97);
    staff.writeInt32LE(((2001 - age) << 16) | 194, id * 110 + 16);
    const player = players.subarray(id * 70);
    player.writeInt32LE(id);
    player.writeInt16LE(ca, 5);
    player.writeInt16LE(180, 7);
    player[15] = 20;
  }
  const general = Buffer.alloc(3952);
  general.write("3.9.68", 2004);
  general.writeInt32LE((2001 << 16) | 194, 3944);
  blocks.set("first_names.dat", names);
  blocks.set("staff.dat", staff);
  blocks.set("player.dat", players);
  blocks.set("general.dat", general);
  blocks.set("human_manager.dat", Buffer.alloc(0));
  blocks.set("nat_club.dat", Buffer.alloc(0));
  return container([...blocks]);
}

export function uefaSave(missing = true) {
  const blocks = new Map(playerBlocks(0));
  const general = Buffer.alloc(3952);
  general.write("3.9.68", 2004);
  general.writeInt32LE((2001 << 16) + 194, 3944);
  const competitions = Buffer.alloc(329 * 107);
  for (let i = 0; i < 329; i++) competitions.writeInt32LE(i, i * 107);
  competitions.write("UEFA Cup", 328 * 107 + 4);
  const clubs = Buffer.alloc(581 * 118);
  const cup = Buffer.alloc(25741);
  const state = cup.subarray(15472);
  cup.write("UEFA Cup_328.tmp");
  cup.writeInt32LE(1, 80);
  cup.writeInt32LE(118, 84);
  cup.writeInt32LE(118, 88);
  for (const [offset, value] of [[23, 8], [25, 145], [27, 2001], [48, 328], [52, 207], [9395, 145], [9397, 35]]) {
    state.writeUInt16LE(value, offset);
  }
  for (let i = 0; i < 145; i++) {
    state.writeInt32LE(i >= 118 || (missing && i === 1) ? -1 : i, 884 + i * 6);
    if (i >= 118) continue;
    const code = i < 83 ? 2 : 1;
    const club = clubs.subarray(i * 581);
    club.writeInt32LE(i);
    club.write(`Club ${i}`, 4);
    club.writeInt32LE(i, 83);
    club.writeInt32LE(328, 475);
    club[479] = code;
    cup.writeInt32LE(i, 92 + i * 118);
    state[884 + i * 6 + 4] = code;
    if (code === 1) {
      const bye = 9399 + (i - 83) * 6;
      state.writeInt32LE(i, bye);
      state[bye + 4] = 3;
    }
  }
  blocks.set("club.dat", clubs);
  blocks.set("general.dat", general);
  blocks.set("club_comp.dat", competitions);
  blocks.set("UEFA Cup_328.tmp", cup);
  blocks.set("fixtures_2001.tmp", Buffer.alloc(4));
  return container([...blocks]);
}

export function competitionSave(targetDay = 5) {
  const blocks = new Map(playerBlocks(0));
  const clubs = Buffer.alloc(581 * 3);
  for (const [id, name] of ["Home FC", "Away FC", "Cup FC"].entries()) {
    clubs.writeInt32LE(id, 581 * id);
    clubs.write(name, 581 * id + 4);
  }
  const general = Buffer.alloc(3952);
  general.writeInt32LE(2001 << 16, 3944);
  const competitions = Buffer.alloc(214);
  competitions.write("National League", 4);
  competitions.writeInt32LE(1, 107);
  competitions.write("National Cup", 111);
  // Moving the first fixture past the other 20 takes it onto a second page.
  const matches = [[0, 0, 1, targetDay], [1, 2, 0, 6], [1, 1, 2, 7]];
  for (let day = 8; day < 28; day++) matches.push([0, 1, 2, day]);
  const fixtures = Buffer.alloc(4 + 79 * matches.length);
  fixtures.writeInt32LE(matches.length);
  for (const [index, [competition, home, away, day]] of matches.entries()) {
    const row = fixtures.subarray(4 + 79 * index);
    row.writeInt32LE(competition);
    row.writeInt32LE(-1, 8);
    row.writeInt32LE(home, 12);
    row.writeInt32LE(away, 16);
    row.writeUInt16LE(2001, 40);
    row.writeUInt16LE(day, 42);
    row.writeUInt16LE(2001, 44);
    row.fill(255, 67, 71);
  }
  blocks.set("club.dat", clubs);
  blocks.set("general.dat", general);
  blocks.set("club_comp.dat", competitions);
  blocks.set("fixtures_2001.tmp", fixtures);
  return container([...blocks]);
}

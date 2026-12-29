// Campaign resident cards, followed by Ana’s complete worker roll.
const names = [
  'Ada Rill', 'Petar Cole', 'Nika Bas', 'Dav Ren', 'Isa Pellin', 'Lio Meer',
  'Niko Fenn', 'Erin Slate', 'Yuri Pan', 'Ira Ko', 'Zia Bram', 'Cala Roy',
  'Dot Nim', 'Jin Fell', 'Mara Low', 'Noel Rook', 'Vera Mossin', 'Jas Tern',
  'Han Red', 'Otis Pine', 'Luz Sen', 'Roba Dell', 'Gail Ivy', 'Sil Valeck',
  'Lena Shore', 'Enzo Ray', 'Kez Yunel', 'Olive Dale', 'Hal River', 'Nell Palm',
  'Remy Day', 'Eno Lark', 'Cam Olm', 'Mei Reed', 'Flo Dart', 'Sam Peat',
  'Tess Sky', 'Miro North', 'Lila Firth', 'Emil Roan', 'Ava Crewe', 'Ned Lime',
  'Jan Gold', 'Ora West', 'Jai Noon', 'Ami Steel', 'Paz Moor', 'Sol Finch',
  'Alma Venn', 'Daro Kite', 'Pia Lorn', 'Ben Orel', 'Sena Fox', 'Teo Grant',
  'Lia Voss', 'Abel Hart', 'Mira Dane', 'Ruy Mossel', 'Ivo Kelm', 'Sofi Bell',
  'Arlo Kai', 'Mae Stone', 'Jules Orr', 'Nia Oat', 'Oli March', 'Tara Wynn',
  'San Birch', 'Mikel Rain', 'Bea Frost', 'Leon Wood', 'Eve Noon', 'Ana Orra',
];

export const roll = names.map((name, i) => {
  const worker = i >= 48;
  const id = (worker ? 'W' : '') + String(worker ? i - 47 : i + 1).padStart(2, '0');
  return {
    id, name, group: worker ? 'Worker' : i < 24 ? 'Medical' : 'Resident',
    ticket: worker ? 'Hook' : ['Round', 'Square', 'Triangle', 'Double cut'][Math.floor(i / 12)],
    baggage: id === '17' ? 'Checked bag' : id === '25' ? 'White kettle' : 'Case',
    pronunciation: id === 'W11' ? 'Ee-vo Kelm' : name,
    stature: i % 3, broad: i % 6 >= 3, hairline: i % 4,
    jacket: Math.floor(i / 4) % 3, scarf: i % 5 === 0, boots: i % 2,
  };
});

export function rollPage(page) {
  const rows = roll.slice(page * 12, page * 12 + 12);
  return rows.map(row => row.id + ' ' + row.name +
    (row.baggage !== 'Case' ? ' · ' + row.baggage : '')).join('   /   ');
}
